use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::AiApprovedUser,
    models::{
        a2ui::{
            build_validated_surface, fallback_text_surface, A2uiMessage, A2uiUserAction,
            LlmA2uiResponse,
        },
        curriculum::{ConceptCard, Exercise, LevelContentJson},
        topic::{LevelRow, TopicDocumentRow, TopicRow, UnitRow},
    },
    services::{
        ai_pipeline::{deterministic_injection_check, guard_tutor_input},
        ai_rate_limit::AiActionKind,
        documents::stored_docs_to_gemini_parts,
        gemini::{
            chat_json_with_context_parts, chat_text_with_context_parts, resolve_runtime_ai_config,
            ChatTurn,
        },
        level_correction::{
            audit_correction_anti_cheat, prepare_and_validate_correction, AuditContext,
            LevelUpdatePayload,
        },
        prompts::{tutor_system_prompt, TutorContext},
    },
    state::AppState,
};

#[derive(Debug, Clone, Deserialize)]
pub struct TutorHistoryMessage {
    pub role: String, // "user" | "assistant" | "model"
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct AskTutorRequest {
    pub level_id: Option<Uuid>,
    #[serde(default)]
    pub unit_id: Option<Uuid>,
    pub step_kind: Option<String>, // "topic" | "concept" | "exercise" | "review"
    pub step_id: Option<String>,
    pub step_index: Option<usize>,
    pub step_checked: Option<bool>,
    pub user_was_correct: Option<bool>,
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub history: Vec<TutorHistoryMessage>,
    #[serde(default)]
    pub user_action: Option<A2uiUserAction>,
}

#[derive(Debug, Serialize)]
pub struct AskTutorResponse {
    pub plain_summary: String,
    pub a2ui_messages: Vec<A2uiMessage>,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_update: Option<LevelUpdatePayload>,
}

fn truncate_chars(input: &str, max_chars: usize) -> String {
    input.trim().chars().take(max_chars).collect()
}

pub fn normalize_chat_turns(history: &[TutorHistoryMessage], question: &str) -> Vec<ChatTurn> {
    let mut turns: Vec<ChatTurn> = Vec::new();

    let non_empty: Vec<&TutorHistoryMessage> = history
        .iter()
        .filter(|m| !m.content.trim().is_empty())
        .collect();
    let start = non_empty.len().saturating_sub(12);

    for msg in &non_empty[start..] {
        let role = match msg.role.trim().to_ascii_lowercase().as_str() {
            "assistant" | "model" => "model".to_string(),
            _ => "user".to_string(),
        };
        let text = truncate_chars(&msg.content, 2000);
        if text.is_empty() {
            continue;
        }
        if turns.is_empty() && role == "model" {
            continue;
        }
        if let Some(last) = turns.last_mut() {
            if last.role == role {
                last.text.push_str("\n\n");
                last.text.push_str(&text);
                continue;
            }
        }
        turns.push(ChatTurn { role, text });
    }

    let q_clean = truncate_chars(question, 2000);
    if !q_clean.is_empty() {
        if let Some(last) = turns.last_mut() {
            if last.role == "user" {
                last.text.push_str("\n\n");
                last.text.push_str(&q_clean);
                return turns;
            }
        }
        turns.push(ChatTurn {
            role: "user".to_string(),
            text: q_clean,
        });
    }

    turns
}

fn format_concept_card(card: &ConceptCard) -> String {
    let mut out = format!(
        "Concept Card (ID: \"{}\"): \"{}\"\nBody: {}\nKey Takeaway: {}",
        card.id, card.title, card.body, card.key_takeaway
    );
    if let Some(ref mnemonic) = card.mnemonic {
        if !mnemonic.trim().is_empty() {
            out.push_str(&format!("\nMnemonic: {mnemonic}"));
        }
    }
    if let Some(ref example) = card.example {
        if !example.trim().is_empty() {
            out.push_str(&format!("\nExample: {example}"));
        }
    }
    out
}

fn format_exercise(ex: &Exercise, checked: bool, user_was_correct: Option<bool>) -> String {
    let ex_id = ex.id();
    let status_line = if checked {
        match user_was_correct {
            Some(true) => "Learner Status: Already checked and answered CORRECTLY.",
            Some(false) => "Learner Status: Already checked and MISSED this exercise.",
            None => "Learner Status: Already checked.",
        }
    } else {
        "Learner Status: Not yet submitted (keep answer hidden unless explicitly asked!)."
    };

    let body = match ex {
        Exercise::MultipleChoice {
            prompt,
            options,
            correct_index,
            explanation,
            misconception_note,
            hint,
            ..
        } => {
            let opts = options
                .iter()
                .enumerate()
                .map(|(i, o)| format!("  {}) {}", i + 1, o))
                .collect::<Vec<_>>()
                .join("\n");
            let correct_opt = options
                .get(*correct_index)
                .map(|s| s.as_str())
                .unwrap_or("unknown");
            format!(
                "Exercise Type: Multiple Choice\n{status_line}\nPrompt: {prompt}\nOptions:\n{opts}\nHint: {}\nTutor Reference — Correct Answer: {correct_opt}\nExplanation: {explanation}\nCommon Misconception: {misconception_note}",
                hint.as_deref().unwrap_or("None")
            )
        }
        Exercise::FillBlank {
            prompt,
            sentence_parts,
            correct_answers,
            word_bank,
            explanation,
            misconception_note,
            hint,
            ..
        } => {
            format!(
                "Exercise Type: Fill in the Blank\n{status_line}\nPrompt: {prompt}\nSentence parts: {sentence_parts:?}\nWord bank: {word_bank:?}\nHint: {}\nTutor Reference — Correct Answers: {correct_answers:?}\nExplanation: {explanation}\nCommon Misconception: {misconception_note}",
                hint.as_deref().unwrap_or("None")
            )
        }
        Exercise::MatchPairs {
            prompt,
            pairs,
            explanation,
            misconception_note,
            hint,
            ..
        } => {
            let pair_lines = pairs
                .iter()
                .map(|p| format!("  - {} <-> {}", p.left, p.right))
                .collect::<Vec<_>>()
                .join("\n");
            format!(
                "Exercise Type: Match Pairs\n{status_line}\nPrompt: {prompt}\nHint: {}\nTutor Reference — Correct Pairs:\n{pair_lines}\nExplanation: {explanation}\nCommon Misconception: {misconception_note}",
                hint.as_deref().unwrap_or("None")
            )
        }
        Exercise::OrderSequence {
            prompt,
            items,
            explanation,
            misconception_note,
            hint,
            ..
        } => {
            format!(
                "Exercise Type: Order Sequence\n{status_line}\nPrompt: {prompt}\nHint: {}\nTutor Reference — Canonical Order: {items:?}\nExplanation: {explanation}\nCommon Misconception: {misconception_note}",
                hint.as_deref().unwrap_or("None")
            )
        }
        Exercise::TrueFalseSpot {
            prompt,
            statement,
            is_true,
            flawed_segment,
            correction,
            explanation,
            misconception_note,
            hint,
            ..
        } => {
            format!(
                "Exercise Type: True/False Spot\n{status_line}\nPrompt: {prompt}\nStatement: \"{statement}\"\nHint: {}\nTutor Reference — Is True: {is_true}, Flawed Segment: {:?}, Correction: {:?}\nExplanation: {explanation}\nCommon Misconception: {misconception_note}",
                hint.as_deref().unwrap_or("None"),
                flawed_segment,
                correction
            )
        }
        Exercise::GuidedActivity {
            prompt,
            category,
            instruction,
            steps,
            starter_code,
            language,
            expected_output,
            estimated_minutes,
            explanation,
            misconception_note,
            hint,
            ..
        } => {
            let steps_text = if steps.is_empty() {
                "None".to_string()
            } else {
                steps
                    .iter()
                    .enumerate()
                    .map(|(i, s)| format!("  {}. {}", i + 1, s))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            format!(
                "Exercise Type: Guided Hands-On Activity ({category})\n{status_line}\nTitle: {prompt}\nEstimated Minutes: {}\nInstruction: {instruction}\nSteps:\n{steps_text}\nLanguage: {}\nStarter Code: {}\nExpected Output / Criteria: {}\nHint: {}\nExplanation: {explanation}\nCommon Misconception: {misconception_note}",
                estimated_minutes
                    .map(|m| m.to_string())
                    .unwrap_or_else(|| "unspecified".to_string()),
                language.as_deref().unwrap_or("none"),
                starter_code.as_deref().unwrap_or("None"),
                expected_output.as_deref().unwrap_or("None"),
                hint.as_deref().unwrap_or("None"),
            )
        }
    };
    format!("Exercise ID: \"{ex_id}\"\n{body}")
}

pub async fn ask_tutor(
    State(state): State<AppState>,
    AiApprovedUser(auth): AiApprovedUser,
    Path(topic_id): Path<Uuid>,
    Json(req): Json<AskTutorRequest>,
) -> Result<Json<AskTutorResponse>, AppError> {
    let raw_question = req.question.trim().to_string();
    let effective_question = if !raw_question.is_empty() {
        if raw_question.chars().count() > 2000 {
            return Err(AppError::BadRequest(
                "Question must be 2000 characters or fewer".to_string(),
            ));
        }
        raw_question.clone()
    } else if let Some(ref action) = req.user_action {
        format!("Action triggered: {}", action.name)
    } else {
        return Err(AppError::BadRequest(
            "Please enter a question for Sprout AI".to_string(),
        ));
    };

    let enrolled: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM topic_enrollments WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_optional(&state.pool)
    .await?;

    if enrolled.is_none() {
        return Err(AppError::Forbidden(
            "You are not enrolled in this topic".to_string(),
        ));
    }

    state
        .ai_rate_limiter
        .check_and_record(auth.id, auth.is_admin, AiActionKind::TutorChat)
        .await?;

    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    let ai_cfg = resolve_runtime_ai_config(&state).await?;

    let docs: Vec<TopicDocumentRow> = sqlx::query_as(
        "SELECT * FROM topic_documents WHERE topic_id = $1 ORDER BY created_at ASC",
    )
    .bind(topic_id)
    .fetch_all(&state.pool)
    .await?;
    let doc_parts = stored_docs_to_gemini_parts(&docs);
    let doc_names: Vec<String> = docs.iter().map(|d| d.filename.clone()).collect();

    // Guard check: always run deterministic injection check; run AI topic-relevance guard on free-text questions
    let action_prompt_text = req
        .user_action
        .as_ref()
        .and_then(|a| a.context.get("prompt").and_then(|v| v.as_str()))
        .unwrap_or("");
    if let Err(reason) = deterministic_injection_check(&effective_question)
        .and_then(|()| deterministic_injection_check(action_prompt_text))
    {
        let surface_id = format!("tutor-guard-{}", Uuid::new_v4());
        let msgs = vec![A2uiMessage::create_surface(
            surface_id,
            "root".to_string(),
            serde_json::json!({}),
            vec![
                serde_json::json!({
                    "id": "root",
                    "component": "Column",
                    "gap": "md",
                    "children": ["guard-callout"]
                }),
                serde_json::json!({
                    "id": "guard-callout",
                    "component": "Callout",
                    "tone": "warning",
                    "title": "Topic & Safety Guard",
                    "body": reason
                }),
            ],
        )];
        return Ok(Json(AskTutorResponse {
            plain_summary: reason,
            a2ui_messages: msgs,
            model: ai_cfg.text_model_id,
            level_update: None,
        }));
    }

    if !raw_question.is_empty() {
        match guard_tutor_input(
            &state.http,
            &ai_cfg,
            &topic.title,
            &topic.description,
            &doc_names,
            &raw_question,
        )
        .await
        {
            Ok(verdict) if !verdict.allowed => {
                let surface_id = format!("tutor-guard-{}", Uuid::new_v4());
                let msgs = vec![A2uiMessage::create_surface(
                    surface_id,
                    "root".to_string(),
                    serde_json::json!({}),
                    vec![
                        serde_json::json!({
                            "id": "root",
                            "component": "Column",
                            "gap": "md",
                            "children": ["guard-callout"]
                        }),
                        serde_json::json!({
                            "id": "guard-callout",
                            "component": "Callout",
                            "tone": "warning",
                            "title": "Let's Stay on Topic",
                            "body": verdict.reason
                        }),
                    ],
                )];
                return Ok(Json(AskTutorResponse {
                    plain_summary: verdict.reason,
                    a2ui_messages: msgs,
                    model: ai_cfg.text_model_id,
                    level_update: None,
                }));
            }
            Ok(_) => {}
            Err(err) => {
                tracing::warn!("Tutor guard check unavailable, continuing with prompt guardrails: {err}");
            }
        }
    }

    let mut units_outline: Option<String> = None;
    let mut unit_row: Option<UnitRow> = None;
    let mut level_row: Option<LevelRow> = None;
    let mut level_content_parsed: Option<LevelContentJson> = None;
    let mut stage_concepts_summary: Option<String> = None;
    let mut active_step_block: Option<String> = None;
    let mut spoiler_guard = false;

    if let Some(level_id) = req.level_id {
        let lvl: LevelRow =
            sqlx::query_as("SELECT * FROM levels WHERE id = $1 AND topic_id = $2")
                .bind(level_id)
                .bind(topic_id)
                .fetch_optional(&state.pool)
                .await?
                .ok_or_else(|| AppError::NotFound("Level not found".to_string()))?;

        let unit: Option<UnitRow> = sqlx::query_as("SELECT * FROM units WHERE id = $1")
            .bind(lvl.unit_id)
            .fetch_optional(&state.pool)
            .await?;

        if let Some(content_val) = lvl.content_json.as_ref() {
            if let Ok(content) = serde_json::from_value::<LevelContentJson>(content_val.clone()) {
                if !content.concept_cards.is_empty() {
                    let summary = content
                        .concept_cards
                        .iter()
                        .map(|c| format!("- {}: {}", c.title, c.key_takeaway))
                        .collect::<Vec<_>>()
                        .join("\n");
                    stage_concepts_summary = Some(summary);
                }

                let step_kind = req.step_kind.as_deref().unwrap_or("");
                let step_id = req.step_id.as_deref().map(str::trim).filter(|s| !s.is_empty());

                if step_kind == "concept" {
                    let matched = step_id
                        .and_then(|sid| content.concept_cards.iter().find(|c| c.id == sid))
                        .or_else(|| {
                            req.step_index
                                .and_then(|idx| content.concept_cards.get(idx))
                        });
                    if let Some(card) = matched {
                        active_step_block = Some(format_concept_card(card));
                    }
                } else if step_kind == "exercise" || step_kind == "review" {
                    let matched = step_id
                        .and_then(|sid| content.exercises.iter().find(|e| e.id() == sid))
                        .or_else(|| req.step_index.and_then(|idx| content.exercises.get(idx)));
                    if let Some(ex) = matched {
                        let checked = req.step_checked.unwrap_or(false);
                        spoiler_guard = !checked && !matches!(ex, Exercise::GuidedActivity { .. });
                        active_step_block =
                            Some(format_exercise(ex, checked, req.user_was_correct));
                    }
                }
                level_content_parsed = Some(content);
            }
        }

        unit_row = unit;
        level_row = Some(lvl);
    } else if let Some(unit_id) = req.unit_id {
        let unit: Option<UnitRow> =
            sqlx::query_as("SELECT * FROM units WHERE id = $1 AND topic_id = $2")
                .bind(unit_id)
                .bind(topic_id)
                .fetch_optional(&state.pool)
                .await?;
        if let Some(ref u) = unit {
            let unit_levels: Vec<LevelRow> = sqlx::query_as(
                "SELECT * FROM levels WHERE unit_id = $1 ORDER BY order_index ASC",
            )
            .bind(u.id)
            .fetch_all(&state.pool)
            .await?;
            let mut summary_lines = Vec::new();
            for lv in &unit_levels {
                if let Some(ref val) = lv.content_json {
                    if let Ok(content) = serde_json::from_value::<LevelContentJson>(val.clone()) {
                        for c in content.concept_cards {
                            summary_lines.push(format!("- {}: {}", c.title, c.key_takeaway));
                        }
                    }
                }
            }
            if !summary_lines.is_empty() {
                stage_concepts_summary = Some(summary_lines.join("\n"));
            }
        }
        unit_row = unit;
    } else {
        let units: Vec<UnitRow> =
            sqlx::query_as("SELECT * FROM units WHERE topic_id = $1 ORDER BY order_index ASC")
                .bind(topic_id)
                .fetch_all(&state.pool)
                .await?;
        if !units.is_empty() {
            let outline = units
                .iter()
                .map(|u| format!("Unit {}: {} — {}", u.order_index, u.title, u.description))
                .collect::<Vec<_>>()
                .join("\n");
            units_outline = Some(outline);
        }
    }

    let can_edit_level = level_row.is_some() && (topic.creator_id == auth.id || auth.is_admin);
    let user_age_band: String =
        sqlx::query_scalar("SELECT learner_age_band FROM users WHERE id = $1")
            .bind(auth.id)
            .fetch_optional(&state.pool)
            .await
            .unwrap_or(None)
            .unwrap_or_else(|| "general".to_string());
    let effective_age_band = if topic.age_band != "general" {
        topic.age_band.as_str()
    } else {
        user_age_band.as_str()
    };

    let ctx = TutorContext {
        topic_title: &topic.title,
        topic_description: &topic.description,
        difficulty: &topic.difficulty,
        age_band: effective_age_band,
        learning_goal: &topic.learning_goal,
        document_names: &doc_names,
        units_outline,
        unit_title: unit_row.as_ref().map(|u| u.title.as_str()),
        unit_description: unit_row.as_ref().map(|u| u.description.as_str()),
        level_title: level_row.as_ref().map(|l| l.title.as_str()),
        level_subtitle: level_row.as_ref().map(|l| l.subtitle.as_str()),
        level_type: level_row.as_ref().map(|l| l.level_type.as_str()),
        stage_concepts_summary,
        active_step_block,
        spoiler_guard,
        can_edit_level,
    };

    let system_prompt = tutor_system_prompt(&ctx);

    let final_user_prompt = if let Some(ref action) = req.user_action {
        format!(
            "{effective_question}\n\n[A2UI userAction triggered: name=\"{}\", context={}]",
            action.name, action.context
        )
    } else {
        effective_question
    };

    let turns = normalize_chat_turns(&req.history, &final_user_prompt);
    let surface_id = format!("tutor-{}", Uuid::new_v4());
    let mut level_update: Option<LevelUpdatePayload> = None;

    let (mut plain_summary, mut a2ui_messages) =
        match chat_json_with_context_parts::<LlmA2uiResponse>(
            &state.http,
            &ai_cfg.api_key,
            &ai_cfg.text_model_id,
            &system_prompt,
            &turns,
            &doc_parts,
        )
        .await
        {
            Ok(mut llm_resp) => {
                let proposed_correction = llm_resp.level_correction.take();
                let (mut summary, mut msgs) = build_validated_surface(llm_resp, surface_id);

                if let Some(proposal) = proposed_correction {
                    if !can_edit_level {
                        append_callout_to_surface(
                            &mut msgs,
                            "warning",
                            "Level Edit Not Applied",
                            "Only the topic creator or an admin can save changes to this level.",
                        );
                    } else if let (Some(lvl), Some(content)) =
                        (level_row.as_ref(), level_content_parsed.as_ref())
                    {
                        match prepare_and_validate_correction(
                            content,
                            &proposal,
                            req.step_kind.as_deref(),
                            req.step_id.as_deref(),
                            req.step_index,
                        ) {
                            Ok(corrected) => {
                                let audit_res = audit_correction_anti_cheat(
                                    &state.http,
                                    &ai_cfg.api_key,
                                    &ai_cfg.text_model_id,
                                    &doc_parts,
                                    &AuditContext {
                                        topic_title: &topic.title,
                                        topic_description: &topic.description,
                                        difficulty: &topic.difficulty,
                                        learning_goal: &topic.learning_goal,
                                        level_title: &lvl.title,
                                        document_names: &doc_names,
                                        user_request: &final_user_prompt,
                                        step_checked: req.step_checked,
                                        proposed_reason: &proposal.reason,
                                        original_item: corrected.original_json(),
                                        updated_item: corrected.updated_json(),
                                    },
                                )
                                .await;

                                match audit_res {
                                    Ok(()) => {
                                        let target_kind = corrected.target_kind().to_string();
                                        let target_id = corrected.target_id().to_string();
                                        let updated_snapshot = corrected.updated_json();
                                        let mut next_content = content.clone();
                                        corrected.apply_to(&mut next_content);
                                        let next_content_val = serde_json::to_value(&next_content)
                                            .map_err(|e| AppError::Internal(e.to_string()))?;

                                        sqlx::query(
                                            "UPDATE levels SET content_json = $2 WHERE id = $1",
                                        )
                                        .bind(lvl.id)
                                        .bind(&next_content_val)
                                        .execute(&state.pool)
                                        .await?;

                                        let _ = sqlx::query(
                                            "UPDATE topics SET updated_at = NOW() WHERE id = $1",
                                        )
                                        .bind(topic_id)
                                        .execute(&state.pool)
                                        .await;

                                        if target_kind == "exercise" && !target_id.is_empty() {
                                            let _ = sqlx::query(
                                                "UPDATE user_mistake_reviews SET exercise_snapshot = $3 WHERE level_id = $1 AND exercise_id = $2",
                                            )
                                            .bind(lvl.id)
                                            .bind(&target_id)
                                            .bind(&updated_snapshot)
                                            .execute(&state.pool)
                                            .await;
                                        }

                                        let reason_text = if proposal.reason.trim().is_empty() {
                                            "Verified and updated this level item.".to_string()
                                        } else {
                                            proposal.reason.trim().to_string()
                                        };
                                        append_callout_to_surface(
                                            &mut msgs,
                                            "takeaway",
                                            "Level Updated",
                                            &reason_text,
                                        );
                                        if !summary.trim().is_empty() {
                                            summary.push_str("\n\n");
                                        }
                                        summary.push_str(&format!("Level updated: {reason_text}"));

                                        level_update = Some(LevelUpdatePayload {
                                            level_id: lvl.id,
                                            content_json: next_content,
                                            target_kind,
                                            target_id,
                                            reason: reason_text,
                                        });
                                    }
                                    Err(reject_reason) => {
                                        tracing::info!(
                                            level_id = %lvl.id,
                                            "Level correction rejected by anti-cheat audit: {reject_reason}"
                                        );
                                        append_callout_to_surface(
                                            &mut msgs,
                                            "warning",
                                            "Edit Not Applied",
                                            &reject_reason,
                                        );
                                        if !summary.trim().is_empty() {
                                            summary.push_str("\n\n");
                                        }
                                        summary.push_str(&format!("Edit not applied: {reject_reason}"));
                                    }
                                }
                            }
                            Err(validation_err) => {
                                tracing::warn!(
                                    level_id = %lvl.id,
                                    "Level correction failed structural validation: {validation_err}"
                                );
                                append_callout_to_surface(
                                    &mut msgs,
                                    "warning",
                                    "Edit Not Applied",
                                    &validation_err,
                                );
                            }
                        }
                    }
                }

                (summary, msgs)
            }
            Err(AppError::ExternalApi(msg)) if msg.contains("invalid A2UI JSON") => {
                tracing::warn!("Falling back to plain-text A2UI surface: {msg}");
                let fallback_sys = if doc_names.is_empty() {
                    format!(
                        "You are Sprout AI, a concise, friendly tutor for \"{}\" ({}). Answer the learner's question clearly in 2-3 short paragraphs without JSON.",
                        topic.title, topic.difficulty
                    )
                } else {
                    format!(
                        "You are Sprout AI, a concise, friendly tutor for \"{}\" ({}). Answer the learner's question strictly from the attached uploaded document(s) ({}) in 2-3 short paragraphs without JSON.",
                        topic.title,
                        topic.difficulty,
                        doc_names.join(", ")
                    )
                };
                let plain = chat_text_with_context_parts(
                    &state.http,
                    &ai_cfg.api_key,
                    &ai_cfg.text_model_id,
                    &fallback_sys,
                    &turns,
                    &doc_parts,
                    false,
                )
                .await?;
                let msgs = fallback_text_surface(&plain, surface_id);
                (plain, msgs)
            }
            Err(err) => return Err(err),
        };

    Ok(Json(AskTutorResponse {
        plain_summary,
        a2ui_messages,
        model: ai_cfg.text_model_id,
        level_update,
    }))
}

fn append_callout_to_surface(
    messages: &mut Vec<A2uiMessage>,
    tone: &str,
    title: &str,
    body: &str,
) {
    let callout_id = format!("level-edit-callout-{}", Uuid::new_v4());
    for msg in messages.iter_mut() {
        if let Some(ref mut surface) = msg.create_surface {
            let root_id = surface.root_id.clone();
            if let Some(root) = surface
                .components
                .iter_mut()
                .find(|c| c.get("id").and_then(|v| v.as_str()) == Some(root_id.as_str()))
            {
                if let Some(children) = root.get_mut("children").and_then(|v| v.as_array_mut()) {
                    children.push(serde_json::Value::String(callout_id.clone()));
                    surface.components.push(serde_json::json!({
                        "id": callout_id,
                        "component": "Callout",
                        "tone": tone,
                        "title": title,
                        "body": body,
                    }));
                }
            }
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_chat_turns_drops_leading_model_merges_and_caps_history() {
        let mut history = vec![TutorHistoryMessage {
            role: "assistant".to_string(),
            content: "Leading greeting should drop".to_string(),
        }];
        for i in 0..14 {
            history.push(TutorHistoryMessage {
                role: if i % 2 == 0 { "user" } else { "assistant" }.to_string(),
                content: format!("msg {i}"),
            });
        }
        history.push(TutorHistoryMessage {
            role: "user".to_string(),
            content: "extra user msg".to_string(),
        });

        let turns = normalize_chat_turns(&history, "What does ownership mean?");
        assert_eq!(turns.first().unwrap().role, "user");
        assert!(turns.len() <= 13);
        let last = turns.last().unwrap();
        assert_eq!(last.role, "user");
        assert!(last.text.contains("extra user msg"));
        assert!(last.text.contains("What does ownership mean?"));
    }

    #[test]
    fn tutor_prompt_enforces_spoiler_guard_only_when_unchecked() {
        let base_ctx = TutorContext {
            topic_title: "Rust Basics",
            topic_description: "Ownership and borrowing",
            difficulty: "beginner",
            age_band: "general",
            learning_goal: "Write safe Rust",
            document_names: &[],
            units_outline: None,
            unit_title: Some("Unit 1"),
            unit_description: Some("Core ownership"),
            level_title: Some("Moves"),
            level_subtitle: Some("Who owns what"),
            level_type: Some("lesson"),
            stage_concepts_summary: None,
            active_step_block: Some("Question: What happens on s2 = s1?".to_string()),
            spoiler_guard: true,
            can_edit_level: true,
        };
        let guarded = tutor_system_prompt(&base_ctx);
        assert!(guarded.contains("SPOILER GUARD (ACTIVE)"));
        assert!(guarded.contains("ALLOWED A2UI COMPONENT CATALOG"));

        let unguarded = tutor_system_prompt(&TutorContext {
            spoiler_guard: false,
            ..base_ctx
        });
        assert!(!unguarded.contains("SPOILER GUARD (ACTIVE)"));
        assert!(unguarded.contains("POST-CHECK / CONCEPT MODE"));
    }
}
