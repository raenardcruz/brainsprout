use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    crypto::decrypt_secret,
    error::AppError,
    models::{
        curriculum::strip_json_fences,
        settings::{AppSettingsRow, DiscoveredModel},
    },
    state::AppState,
};

#[derive(Clone, Debug)]
pub struct RuntimeAiConfig {
    pub api_key: String,
    pub text_model_id: String,
    pub image_model_id: String,
    pub image_generation_mode: String,
    pub max_images_per_unit: i32,
}

pub async fn resolve_runtime_ai_config(state: &AppState) -> Result<RuntimeAiConfig, AppError> {
    let settings: AppSettingsRow = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;

    let api_key = if let Some(enc) = settings.gemini_api_key_enc.as_deref() {
        decrypt_secret(enc, &state.config.app_encryption_key)?
    } else if let Some(fallback) = state.config.gemini_api_key_fallback.clone() {
        fallback
    } else {
        return Err(AppError::BadRequest(
            "Gemini API key is not configured yet. Ask an admin to set it in Settings."
                .to_string(),
        ));
    };

    Ok(RuntimeAiConfig {
        api_key,
        text_model_id: settings.active_text_model_id,
        image_model_id: settings.active_image_model_id,
        image_generation_mode: settings.image_generation_mode,
        max_images_per_unit: settings.max_images_per_unit,
    })
}

#[derive(Debug, Deserialize)]
struct GeminiCandidateResponse {
    candidates: Option<Vec<GeminiCandidate>>,
    error: Option<GeminiErrorBody>,
}

#[derive(Debug, Deserialize)]
struct GeminiErrorBody {
    message: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GeminiCandidate {
    content: Option<GeminiContent>,
    #[serde(alias = "finishReason", alias = "finish_reason")]
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GeminiContent {
    parts: Option<Vec<GeminiPart>>,
}

#[derive(Debug, Deserialize)]
struct GeminiPart {
    text: Option<String>,
    #[serde(default)]
    thought: Option<bool>,
    #[serde(alias = "inlineData", alias = "inline_data")]
    inline_data: Option<GeminiInlineData>,
}

#[derive(Debug, Deserialize)]
struct GeminiInlineData {
    #[serde(alias = "mimeType", alias = "mime_type")]
    mime_type: String,
    data: String,
}

#[derive(Clone, Debug)]
pub struct ChatTurn {
    pub role: String, // "user" or "model"
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeminiPartInput {
    Text(String),
    InlineData { mime_type: String, data: String },
}

#[derive(Clone, Debug)]
pub struct MultimodalTurn {
    pub role: String,
    pub parts: Vec<GeminiPartInput>,
}

impl GeminiPartInput {
    fn to_json(&self) -> Value {
        match self {
            GeminiPartInput::Text(text) => json!({ "text": text }),
            GeminiPartInput::InlineData { mime_type, data } => json!({
                "inlineData": {
                    "mimeType": mime_type,
                    "data": data
                }
            }),
        }
    }
}

pub fn attach_context_parts(
    turns: &[ChatTurn],
    context_parts: &[GeminiPartInput],
) -> Vec<MultimodalTurn> {
    let mut attached = false;
    turns
        .iter()
        .map(|t| {
            let mut parts = Vec::new();
            if !attached && !context_parts.is_empty() && t.role == "user" {
                parts.extend(context_parts.iter().cloned());
                attached = true;
            }
            parts.push(GeminiPartInput::Text(t.text.clone()));
            MultimodalTurn {
                role: t.role.clone(),
                parts,
            }
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
struct TextGenerationOptions {
    json_mode: bool,
    temperature: f32,
    desired_max_output_tokens: u32,
}

#[derive(Clone, Debug)]
struct GeminiTextOutput {
    text: String,
    finish_reason: Option<String>,
}

fn model_max_output_tokens_cap(model_id: &str) -> u32 {
    let lower = model_id.trim().to_ascii_lowercase();
    if lower.starts_with("gemini-2.5")
        || lower.starts_with("gemini-3")
        || lower.starts_with("gemini-4")
        || lower.ends_with("-latest")
        || lower.contains("thinking")
    {
        65536
    } else {
        8192
    }
}

fn effective_max_output_tokens(model_id: &str, desired: u32) -> u32 {
    desired.min(model_max_output_tokens_cap(model_id))
}

fn extract_candidate_text_and_reason(
    payload: GeminiCandidateResponse,
    json_mode: bool,
) -> (String, Option<String>) {
    let Some(candidate) = payload.candidates.and_then(|c| c.into_iter().next()) else {
        return (String::new(), None);
    };
    let finish_reason = candidate.finish_reason;
    let parts = candidate
        .content
        .and_then(|c| c.parts)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.thought != Some(true))
        .filter_map(|p| p.text)
        .collect::<Vec<_>>();

    let joined = if json_mode {
        parts.join("")
    } else {
        parts.join("\n")
    };

    (joined.trim().to_string(), finish_reason)
}

async fn call_gemini_text_raw_with_options(
    http: &reqwest::Client,
    api_key: &str,
    model_id: &str,
    system_prompt: &str,
    context_parts: &[GeminiPartInput],
    user_prompt: &str,
    opts: TextGenerationOptions,
) -> Result<GeminiTextOutput, AppError> {
    let mut parts = context_parts.to_vec();
    parts.push(GeminiPartInput::Text(user_prompt.to_string()));
    let turns = [MultimodalTurn {
        role: "user".to_string(),
        parts,
    }];
    chat_multimodal_with_options(http, api_key, model_id, system_prompt, &turns, opts).await
}

pub async fn chat_text_with_context_parts(
    http: &reqwest::Client,
    api_key: &str,
    model_id: &str,
    system_prompt: &str,
    turns: &[ChatTurn],
    context_parts: &[GeminiPartInput],
    json_mode: bool,
) -> Result<String, AppError> {
    let opts = TextGenerationOptions {
        json_mode,
        temperature: if json_mode { 0.65 } else { 0.6 },
        desired_max_output_tokens: if json_mode { 8192 } else { 4096 },
    };
    let mm_turns = attach_context_parts(turns, context_parts);
    let output =
        chat_multimodal_with_options(http, api_key, model_id, system_prompt, &mm_turns, opts)
            .await?;
    Ok(output.text)
}

async fn chat_multimodal_with_options(
    http: &reqwest::Client,
    api_key: &str,
    model_id: &str,
    system_prompt: &str,
    turns: &[MultimodalTurn],
    opts: TextGenerationOptions,
) -> Result<GeminiTextOutput, AppError> {
    if turns.is_empty() {
        return Err(AppError::BadRequest(
            "At least one chat message is required".to_string(),
        ));
    }

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{model_id}:generateContent"
    );

    let max_output_tokens = effective_max_output_tokens(model_id, opts.desired_max_output_tokens);
    let mut generation_config = json!({
        "temperature": opts.temperature,
        "maxOutputTokens": max_output_tokens
    });
    if opts.json_mode {
        generation_config["responseMimeType"] = json!("application/json");
    }

    let contents: Vec<Value> = turns
        .iter()
        .map(|t| {
            let parts_json: Vec<Value> = t.parts.iter().map(GeminiPartInput::to_json).collect();
            json!({
                "role": t.role,
                "parts": parts_json
            })
        })
        .collect();

    let body = json!({
        "systemInstruction": {
            "parts": [{ "text": system_prompt }]
        },
        "contents": contents,
        "generationConfig": generation_config
    });

    let resp = http
        .post(&url)
        .header("x-goog-api-key", api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| AppError::ExternalApi(format!("Failed to connect to Gemini: {e}")))?;

    let status = resp.status();
    let resp_text = resp
        .text()
        .await
        .map_err(|e| AppError::ExternalApi(format!("Failed reading Gemini response: {e}")))?;

    let payload: GeminiCandidateResponse = serde_json::from_str(&resp_text).map_err(|e| {
        let snippet: String = resp_text.chars().take(240).collect();
        AppError::ExternalApi(format!(
            "Invalid Gemini response payload (HTTP {status}): {e} — {snippet}"
        ))
    })?;

    if !status.is_success() {
        let msg = payload
            .error
            .and_then(|e| e.message)
            .unwrap_or_else(|| format!("HTTP {status}"));
        return Err(AppError::ExternalApi(format!(
            "Gemini API error ({model_id}): {msg}"
        )));
    }

    let (text, finish_reason) = extract_candidate_text_and_reason(payload, opts.json_mode);

    if text.is_empty() {
        let reason_suffix = finish_reason
            .as_deref()
            .map(|r| format!(" (finishReason: {r})"))
            .unwrap_or_default();
        return Err(AppError::ExternalApi(format!(
            "Gemini returned an empty text response{reason_suffix}"
        )));
    }

    Ok(GeminiTextOutput {
        text,
        finish_reason,
    })
}

pub async fn chat_json_with_context_parts<T: DeserializeOwned>(
    http: &reqwest::Client,
    api_key: &str,
    model_id: &str,
    system_prompt: &str,
    turns: &[ChatTurn],
    context_parts: &[GeminiPartInput],
) -> Result<T, AppError> {
    let initial_opts = TextGenerationOptions {
        json_mode: true,
        temperature: 0.65,
        desired_max_output_tokens: 8192,
    };
    let mm_turns = attach_context_parts(turns, context_parts);
    let output = chat_multimodal_with_options(
        http,
        api_key,
        model_id,
        system_prompt,
        &mm_turns,
        initial_opts,
    )
    .await?;
    let cleaned = strip_json_fences(&output.text);

    match serde_json::from_str::<T>(&cleaned) {
        Ok(parsed) => Ok(parsed),
        Err(first_err) => {
            tracing::warn!(
                model = %model_id,
                finish_reason = ?output.finish_reason,
                chars = cleaned.len(),
                "Gemini A2UI JSON parse failed, attempting 1-shot repair: {first_err}"
            );
            let last_question = turns
                .last()
                .map(|t| t.text.as_str())
                .unwrap_or("Clarify the topic");
            let repair_prompt = if output.finish_reason.as_deref() == Some("MAX_TOKENS") {
                format!(
                    "The previous A2UI JSON output was truncated because it hit the output token limit. Regenerate the COMPLETE valid JSON matching the requested A2UI schema, keeping component text concise so it finishes cleanly with zero markdown fences.\n\nLearner request:\n{last_question}"
                )
            } else {
                format!(
                    "The previous output had a JSON syntax/schema error ({first_err}). Fix it to strictly match the requested A2UI JSON schema and return ONLY valid JSON with zero markdown fences.\n\nLearner request:\n{last_question}\n\nMalformed JSON to fix:\n{cleaned}"
                )
            };
            let repair_opts = TextGenerationOptions {
                json_mode: true,
                temperature: 0.2,
                desired_max_output_tokens: 8192,
            };
            let repaired = call_gemini_text_raw_with_options(
                http,
                api_key,
                model_id,
                system_prompt,
                context_parts,
                &repair_prompt,
                repair_opts,
            )
            .await?;
            let repaired_clean = strip_json_fences(&repaired.text);
            serde_json::from_str::<T>(&repaired_clean).map_err(|e| {
                let reason_suffix = match repaired.finish_reason.as_deref() {
                    Some("MAX_TOKENS") => " (finishReason: MAX_TOKENS)".to_string(),
                    _ => String::new(),
                };
                AppError::ExternalApi(format!(
                    "AI generated invalid A2UI JSON even after repair: {e}{reason_suffix}"
                ))
            })
        }
    }
}

pub async fn generate_json_with_documents<T: DeserializeOwned>(
    http: &reqwest::Client,
    api_key: &str,
    model_id: &str,
    system_prompt: &str,
    document_parts: &[GeminiPartInput],
    user_prompt: &str,
) -> Result<T, AppError> {
    let initial_opts = TextGenerationOptions {
        json_mode: true,
        temperature: 0.65,
        desired_max_output_tokens: 32768,
    };
    let output = call_gemini_text_raw_with_options(
        http,
        api_key,
        model_id,
        system_prompt,
        document_parts,
        user_prompt,
        initial_opts,
    )
    .await?;
    let cleaned = strip_json_fences(&output.text);

    match serde_json::from_str::<T>(&cleaned) {
        Ok(parsed) => Ok(parsed),
        Err(first_err) => {
            tracing::warn!(
                model = %model_id,
                finish_reason = ?output.finish_reason,
                chars = cleaned.len(),
                "Gemini JSON parse failed, attempting 1-shot repair: {first_err}"
            );
            let repair_prompt = if output.finish_reason.as_deref() == Some("MAX_TOKENS") {
                format!(
                    "The previous JSON output was truncated because it hit the output token limit. Regenerate the COMPLETE valid JSON matching the schema in the original request below, keeping concept card bodies, examples, explanations, and misconception notes concise (1-2 short sentences each) so the entire JSON completes without truncation and with zero markdown fences.\n\nOriginal request:\n{user_prompt}"
                )
            } else {
                format!(
                    "The previous output had a JSON syntax/schema error ({first_err}). Fix it to strictly match the schema in the original request below and return ONLY valid JSON with zero markdown fences.\n\nOriginal request:\n{user_prompt}\n\nMalformed JSON to fix:\n{cleaned}"
                )
            };
            let repair_opts = TextGenerationOptions {
                json_mode: true,
                temperature: 0.2,
                desired_max_output_tokens: 32768,
            };
            let repaired = call_gemini_text_raw_with_options(
                http,
                api_key,
                model_id,
                system_prompt,
                document_parts,
                &repair_prompt,
                repair_opts,
            )
            .await?;
            let repaired_clean = strip_json_fences(&repaired.text);
            serde_json::from_str::<T>(&repaired_clean).map_err(|e| {
                let reason_suffix = match repaired.finish_reason.as_deref() {
                    Some("MAX_TOKENS") => " (finishReason: MAX_TOKENS)".to_string(),
                    _ => String::new(),
                };
                AppError::ExternalApi(format!(
                    "AI generated invalid JSON even after repair: {e}{reason_suffix}"
                ))
            })
        }
    }
}

pub async fn generate_image(
    http: &reqwest::Client,
    api_key: &str,
    model_id: &str,
    prompt: &str,
) -> Result<(Vec<u8>, String), AppError> {
    let styled_prompt = format!(
        "Clean flat modern educational diagram illustration on a soft cream background, friendly modern flat vector clarity, high contrast, minimal text labels: {prompt}"
    );

    // Support Imagen models via :predict as well as Gemini native image models via :generateContent
    if model_id.to_ascii_lowercase().starts_with("imagen-") {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{model_id}:predict"
        );
        let body = json!({
            "instances": [{ "prompt": styled_prompt }],
            "parameters": { "sampleCount": 1, "aspectRatio": "16:9" }
        });
        let resp = http
            .post(&url)
            .header("x-goog-api-key", api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::ExternalApi(format!("Imagen request failed: {e}")))?;

        let status = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| AppError::ExternalApi(format!("Invalid Imagen response: {e}")))?;
        if !status.is_success() {
            return Err(AppError::ExternalApi(format!(
                "Imagen error ({status}): {}",
                val.to_string().chars().take(280).collect::<String>()
            )));
        }
        let b64 = val["predictions"][0]["bytesBase64Encoded"]
            .as_str()
            .ok_or_else(|| AppError::ExternalApi("No image bytes in Imagen response".to_string()))?;
        let mime = val["predictions"][0]["mimeType"]
            .as_str()
            .unwrap_or("image/png")
            .to_string();
        let bytes = B64
            .decode(b64)
            .map_err(|e| AppError::ExternalApi(format!("Invalid base64 image: {e}")))?;
        return Ok((bytes, mime));
    }

    // Standard Gemini native image generation (omit systemInstruction to avoid 400 Bad Request)
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{model_id}:generateContent"
    );
    let body = json!({
        "contents": [{
            "parts": [{ "text": styled_prompt }]
        }],
        "generationConfig": {
            "responseModalities": ["IMAGE"],
            "imageConfig": {
                "aspectRatio": "16:9"
            }
        }
    });

    let resp = http
        .post(&url)
        .header("x-goog-api-key", api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| AppError::ExternalApi(format!("Gemini image request failed: {e}")))?;

    let status = resp.status();
    let payload: GeminiCandidateResponse = resp
        .json()
        .await
        .map_err(|e| AppError::ExternalApi(format!("Invalid Gemini image response: {e}")))?;

    if !status.is_success() {
        let msg = payload
            .error
            .and_then(|e| e.message)
            .unwrap_or_else(|| format!("HTTP {status}"));
        return Err(AppError::ExternalApi(format!(
            "Gemini image error ({model_id}): {msg}"
        )));
    }

    let inline = payload
        .candidates
        .and_then(|mut c| c.pop())
        .and_then(|c| c.content)
        .and_then(|c| c.parts)
        .unwrap_or_default()
        .into_iter()
        .find_map(|p| p.inline_data)
        .ok_or_else(|| {
            AppError::ExternalApi(format!(
                "Model '{model_id}' did not return inline image data"
            ))
        })?;

    let bytes = B64
        .decode(&inline.data)
        .map_err(|e| AppError::ExternalApi(format!("Failed decoding image base64: {e}")))?;

    Ok((bytes, inline.mime_type))
}

pub async fn test_api_key(
    http: &reqwest::Client,
    api_key: &str,
    model_id: &str,
) -> Result<String, AppError> {
    let opts = TextGenerationOptions {
        json_mode: false,
        temperature: 0.2,
        desired_max_output_tokens: 1024,
    };
    let output = call_gemini_text_raw_with_options(
        http,
        api_key,
        model_id,
        "Reply briefly.",
        &[],
        "Reply with exact words: BrainSprout connected!",
        opts,
    )
    .await?;
    Ok(output.text)
}

#[derive(Debug, Deserialize)]
struct GeminiListModelsResponse {
    models: Option<Vec<GeminiListedModel>>,
    error: Option<GeminiErrorBody>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiListedModel {
    name: String,
    display_name: Option<String>,
    description: Option<String>,
    supported_generation_methods: Option<Vec<String>>,
}

pub async fn discover_models(
    http: &reqwest::Client,
    api_key: &str,
    existing_ids: &[String],
) -> Result<Vec<DiscoveredModel>, AppError> {
    let url = "https://generativelanguage.googleapis.com/v1beta/models?pageSize=100";
    let resp = http
        .get(url)
        .header("x-goog-api-key", api_key)
        .send()
        .await
        .map_err(|e| AppError::ExternalApi(format!("Failed listing Gemini models: {e}")))?;

    let status = resp.status();
    let payload: GeminiListModelsResponse = resp
        .json()
        .await
        .map_err(|e| AppError::ExternalApi(format!("Invalid models list response: {e}")))?;

    if !status.is_success() {
        let msg = payload
            .error
            .and_then(|e| e.message)
            .unwrap_or_else(|| format!("HTTP {status}"));
        return Err(AppError::ExternalApi(format!(
            "Failed to discover models: {msg}"
        )));
    }

    let mut out = Vec::new();
    for m in payload.models.unwrap_or_default() {
        let clean_id = m.name.strip_prefix("models/").unwrap_or(&m.name).to_string();
        let methods = m.supported_generation_methods.unwrap_or_default();
        if !methods
            .iter()
            .any(|meth| meth == "generateContent" || meth == "predict")
        {
            continue;
        }

        let lower = clean_id.to_ascii_lowercase();
        let suggested_type = if lower.contains("image")
            || lower.contains("imagen")
            || lower.contains("nano-banana")
        {
            "image"
        } else {
            "text"
        }
        .to_string();

        out.push(DiscoveredModel {
            already_registered: existing_ids.contains(&clean_id),
            model_id: clean_id.clone(),
            display_name: m.display_name.unwrap_or(clean_id),
            suggested_type,
            description: m.description.unwrap_or_default(),
        });
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effective_max_output_tokens_respects_model_caps() {
        assert_eq!(effective_max_output_tokens("gemini-2.5-flash", 32768), 32768);
        assert_eq!(effective_max_output_tokens("gemini-2.5-pro", 32768), 32768);
        assert_eq!(effective_max_output_tokens("gemini-3-flash-preview", 65536), 65536);
        assert_eq!(effective_max_output_tokens("gemini-flash-latest", 32768), 32768);
        assert_eq!(effective_max_output_tokens("gemini-2.0-flash", 32768), 8192);
        assert_eq!(effective_max_output_tokens("gemini-1.5-pro", 32768), 8192);
        assert_eq!(effective_max_output_tokens("gemma-3-27b-it", 32768), 8192);
    }

    #[test]
    fn extract_candidate_text_filters_thoughts_and_joins_json_without_newlines() {
        let payload: GeminiCandidateResponse = serde_json::from_value(json!({
            "candidates": [{
                "finishReason": "MAX_TOKENS",
                "content": {
                    "parts": [
                        { "text": "internal reasoning", "thought": true },
                        { "text": "{\"hello\":" },
                        { "text": "\"world\"}" }
                    ]
                }
            }]
        }))
        .unwrap();

        let (text, reason) = extract_candidate_text_and_reason(payload, true);
        assert_eq!(text, "{\"hello\":\"world\"}");
        assert_eq!(reason.as_deref(), Some("MAX_TOKENS"));
    }

    #[test]
    fn attach_context_parts_prepends_only_to_first_user_turn_and_serializes() {
        let turns = vec![
            ChatTurn {
                role: "user".to_string(),
                text: "First question".to_string(),
            },
            ChatTurn {
                role: "model".to_string(),
                text: "First answer".to_string(),
            },
            ChatTurn {
                role: "user".to_string(),
                text: "Follow up".to_string(),
            },
        ];
        let ctx = vec![
            GeminiPartInput::Text("Source doc".to_string()),
            GeminiPartInput::InlineData {
                mime_type: "application/pdf".to_string(),
                data: "JVBERi0=".to_string(),
            },
        ];

        let mm = attach_context_parts(&turns, &ctx);
        assert_eq!(mm.len(), 3);
        assert_eq!(mm[0].parts.len(), 3);
        assert_eq!(mm[1].parts.len(), 1);
        assert_eq!(mm[2].parts.len(), 1);

        assert_eq!(
            mm[0].parts[1].to_json(),
            json!({ "inlineData": { "mimeType": "application/pdf", "data": "JVBERi0=" } })
        );
    }
}
