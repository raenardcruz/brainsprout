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
        documents::stored_docs_to_gemini_parts,
        gemini::{
            chat_json_with_context_parts, chat_text_with_context_parts, resolve_runtime_ai_config,
            ChatTurn,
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
        "Concept Card: \"{}\"\nBody: {}\nKey Takeaway: {}",
        card.title, card.body, card.key_takeaway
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
    let status_line = if checked {
        match user_was_correct {
            Some(true) => "Learner Status: Already checked and answered CORRECTLY.",
            Some(false) => "Learner Status: Already checked and MISSED this exercise.",
            None => "Learner Status: Already checked.",
        }
    } else {
        "Learner Status: Not yet submitted (keep answer hidden unless explicitly asked!)."
    };

    match ex {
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
    }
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
        raw_question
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

    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    let ai_cfg = resolve_runtime_ai_config(&state).await?;

    let mut units_outline: Option<String> = None;
    let mut unit_row: Option<UnitRow> = None;
    let mut level_row: Option<LevelRow> = None;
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
            }
        }

        unit_row = unit;
        level_row = Some(lvl);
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

    let docs: Vec<TopicDocumentRow> =
        sqlx::query_as("SELECT * FROM topic_documents WHERE topic_id = $1 ORDER BY created_at ASC")
            .bind(topic_id)
            .fetch_all(&state.pool)
            .await?;
    let doc_parts = stored_docs_to_gemini_parts(&docs);
    let doc_names: Vec<String> = docs.iter().map(|d| d.filename.clone()).collect();

    let ctx = TutorContext {
        topic_title: &topic.title,
        topic_description: &topic.description,
        difficulty: &topic.difficulty,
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

    let (plain_summary, a2ui_messages) = match chat_json_with_context_parts::<LlmA2uiResponse>(
        &state.http,
        &ai_cfg.api_key,
        &ai_cfg.text_model_id,
        &system_prompt,
        &turns,
        &doc_parts,
    )
    .await
    {
        Ok(llm_resp) => build_validated_surface(llm_resp, surface_id),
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
    }))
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
