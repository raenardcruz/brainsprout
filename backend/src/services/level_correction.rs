use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    models::{
        a2ui::LevelCorrectionProposal,
        curriculum::{ConceptCard, Exercise, LevelContentJson},
    },
    services::gemini::{chat_json_with_context_parts, ChatTurn, GeminiPartInput},
};

#[derive(Debug, Clone, Serialize)]
pub struct LevelUpdatePayload {
    pub level_id: uuid::Uuid,
    pub content_json: LevelContentJson,
    pub target_kind: String,
    pub target_id: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub enum CorrectedItem {
    ConceptCard {
        index: usize,
        original: ConceptCard,
        updated: ConceptCard,
    },
    Exercise {
        index: usize,
        original: Exercise,
        updated: Exercise,
    },
}

impl CorrectedItem {
    pub fn target_kind(&self) -> &'static str {
        match self {
            CorrectedItem::ConceptCard { .. } => "concept_card",
            CorrectedItem::Exercise { .. } => "exercise",
        }
    }

    pub fn target_id(&self) -> &str {
        match self {
            CorrectedItem::ConceptCard { updated, .. } => &updated.id,
            CorrectedItem::Exercise { updated, .. } => updated.id(),
        }
    }

    pub fn original_json(&self) -> Value {
        match self {
            CorrectedItem::ConceptCard { original, .. } => {
                serde_json::to_value(original).unwrap_or(Value::Null)
            }
            CorrectedItem::Exercise { original, .. } => {
                serde_json::to_value(original).unwrap_or(Value::Null)
            }
        }
    }

    pub fn updated_json(&self) -> Value {
        match self {
            CorrectedItem::ConceptCard { updated, .. } => {
                serde_json::to_value(updated).unwrap_or(Value::Null)
            }
            CorrectedItem::Exercise { updated, .. } => {
                serde_json::to_value(updated).unwrap_or(Value::Null)
            }
        }
    }

    pub fn apply_to(self, content: &mut LevelContentJson) {
        match self {
            CorrectedItem::ConceptCard { index, updated, .. } => {
                if let Some(slot) = content.concept_cards.get_mut(index) {
                    *slot = updated;
                }
            }
            CorrectedItem::Exercise { index, updated, .. } => {
                if let Some(slot) = content.exercises.get_mut(index) {
                    *slot = updated;
                }
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct CorrectionAuditVerdict {
    approved: bool,
    #[serde(default)]
    reason: String,
}

fn exercise_type_tag(ex: &Exercise) -> &'static str {
    match ex {
        Exercise::MultipleChoice { .. } => "multiple_choice",
        Exercise::FillBlank { .. } => "fill_blank",
        Exercise::MatchPairs { .. } => "match_pairs",
        Exercise::OrderSequence { .. } => "order_sequence",
        Exercise::TrueFalseSpot { .. } => "true_false_spot",
        Exercise::GuidedActivity { .. } => "guided_activity",
    }
}

fn set_exercise_id(ex: &mut Exercise, new_id: String) {
    match ex {
        Exercise::MultipleChoice { id, .. }
        | Exercise::FillBlank { id, .. }
        | Exercise::MatchPairs { id, .. }
        | Exercise::OrderSequence { id, .. }
        | Exercise::TrueFalseSpot { id, .. }
        | Exercise::GuidedActivity { id, .. } => *id = new_id,
    }
}

fn has_unique_non_empty(items: &[String]) -> Result<(), String> {
    let mut seen = HashSet::new();
    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            return Err("Items/options cannot be empty".to_string());
        }
        let key = trimmed.to_ascii_lowercase();
        if !seen.insert(key) {
            return Err(format!("Duplicate item/option detected: \"{trimmed}\""));
        }
    }
    Ok(())
}

pub fn validate_concept_card(card: &ConceptCard) -> Result<(), String> {
    if card.title.trim().is_empty() {
        return Err("Concept card title cannot be empty".to_string());
    }
    if card.body.trim().is_empty() {
        return Err("Concept card body cannot be empty".to_string());
    }
    if card.key_takeaway.trim().is_empty() {
        return Err("Concept card key_takeaway cannot be empty".to_string());
    }
    Ok(())
}

pub fn validate_exercise(ex: &Exercise) -> Result<(), String> {
    match ex {
        Exercise::MultipleChoice {
            prompt,
            options,
            correct_index,
            ..
        } => {
            if prompt.trim().is_empty() {
                return Err("MultipleChoice prompt cannot be empty".to_string());
            }
            if options.len() < 2 {
                return Err("MultipleChoice must have at least 2 options".to_string());
            }
            if *correct_index >= options.len() {
                return Err("MultipleChoice correct_index is out of bounds".to_string());
            }
            has_unique_non_empty(options)?;
            Ok(())
        }
        Exercise::FillBlank {
            prompt,
            sentence_parts,
            correct_answers,
            word_bank,
            ..
        } => {
            if prompt.trim().is_empty() {
                return Err("FillBlank prompt cannot be empty".to_string());
            }
            if correct_answers.is_empty() {
                return Err("FillBlank must have at least 1 correct answer".to_string());
            }
            if sentence_parts.len() != correct_answers.len() + 1 {
                return Err(
                    "FillBlank sentence_parts length must equal correct_answers length + 1"
                        .to_string(),
                );
            }
            if word_bank.len() < correct_answers.len() {
                return Err("FillBlank word_bank must cover all correct_answers".to_string());
            }
            let bank_lower: HashSet<String> = word_bank
                .iter()
                .map(|w| w.trim().to_ascii_lowercase())
                .filter(|w| !w.is_empty())
                .collect();
            for ans in correct_answers {
                let norm = ans.trim().to_ascii_lowercase();
                if norm.is_empty() {
                    return Err("FillBlank correct_answers cannot contain empty values".to_string());
                }
                if !bank_lower.contains(&norm) {
                    return Err(format!(
                        "FillBlank word_bank must include correct answer \"{}\"",
                        ans.trim()
                    ));
                }
            }
            Ok(())
        }
        Exercise::MatchPairs { prompt, pairs, .. } => {
            if prompt.trim().is_empty() {
                return Err("MatchPairs prompt cannot be empty".to_string());
            }
            if pairs.len() < 2 {
                return Err("MatchPairs must have at least 2 pairs".to_string());
            }
            let lefts: Vec<String> = pairs.iter().map(|p| p.left.clone()).collect();
            let rights: Vec<String> = pairs.iter().map(|p| p.right.clone()).collect();
            has_unique_non_empty(&lefts)?;
            has_unique_non_empty(&rights)?;
            Ok(())
        }
        Exercise::OrderSequence { prompt, items, .. } => {
            if prompt.trim().is_empty() {
                return Err("OrderSequence prompt cannot be empty".to_string());
            }
            if items.len() < 2 {
                return Err("OrderSequence must have at least 2 items".to_string());
            }
            has_unique_non_empty(items)?;
            Ok(())
        }
        Exercise::TrueFalseSpot {
            prompt,
            statement,
            is_true,
            flawed_segment,
            correction,
            ..
        } => {
            if prompt.trim().is_empty() {
                return Err("TrueFalseSpot prompt cannot be empty".to_string());
            }
            if statement.trim().is_empty() {
                return Err("TrueFalseSpot statement cannot be empty".to_string());
            }
            if !*is_true {
                let has_flawed = flawed_segment
                    .as_deref()
                    .map(|s| !s.trim().is_empty())
                    .unwrap_or(false);
                let has_corr = correction
                    .as_deref()
                    .map(|s| !s.trim().is_empty())
                    .unwrap_or(false);
                if !has_flawed || !has_corr {
                    return Err(
                        "TrueFalseSpot with is_true=false must provide flawed_segment and correction"
                            .to_string(),
                    );
                }
            }
            Ok(())
        }
        Exercise::GuidedActivity {
            prompt,
            instruction,
            steps,
            ..
        } => {
            if prompt.trim().is_empty() || instruction.trim().is_empty() {
                return Err("GuidedActivity prompt and instruction cannot be empty".to_string());
            }
            if steps.is_empty() || steps.iter().any(|s| s.trim().is_empty()) {
                return Err("GuidedActivity must have at least one non-empty step".to_string());
            }
            Ok(())
        }
    }
}

pub fn prepare_and_validate_correction(
    content: &LevelContentJson,
    proposal: &LevelCorrectionProposal,
    fallback_step_kind: Option<&str>,
    fallback_step_id: Option<&str>,
    fallback_step_index: Option<usize>,
) -> Result<CorrectedItem, String> {
    let kind_norm = proposal.target_kind.trim().to_ascii_lowercase();
    let target_id = proposal
        .target_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            fallback_step_id
                .map(str::trim)
                .filter(|s| !s.is_empty())
        });

    match kind_norm.as_str() {
        "concept" | "concept_card" => {
            let idx = target_id
                .and_then(|sid| content.concept_cards.iter().position(|c| c.id == sid))
                .or_else(|| {
                    proposal
                        .target_index
                        .filter(|&i| i < content.concept_cards.len())
                })
                .or_else(|| {
                    if fallback_step_kind == Some("concept") {
                        fallback_step_index.filter(|&i| i < content.concept_cards.len())
                    } else {
                        None
                    }
                })
                .ok_or_else(|| "Target concept card not found in this level".to_string())?;

            let original = content.concept_cards[idx].clone();
            let mut updated: ConceptCard = serde_json::from_value(proposal.updated_item.clone())
                .map_err(|e| format!("Invalid concept card format: {e}"))?;

            // Preserve stable ID
            if !original.id.trim().is_empty() {
                updated.id = original.id.clone();
            }

            validate_concept_card(&updated)?;

            if serde_json::to_value(&original).ok() == serde_json::to_value(&updated).ok() {
                return Err("No changes detected in concept card".to_string());
            }

            Ok(CorrectedItem::ConceptCard {
                index: idx,
                original,
                updated,
            })
        }
        "exercise" => {
            let idx = target_id
                .and_then(|sid| content.exercises.iter().position(|e| e.id() == sid))
                .or_else(|| {
                    proposal
                        .target_index
                        .filter(|&i| i < content.exercises.len())
                })
                .or_else(|| {
                    if fallback_step_kind == Some("exercise") || fallback_step_kind == Some("review") {
                        fallback_step_index.filter(|&i| i < content.exercises.len())
                    } else {
                        None
                    }
                })
                .ok_or_else(|| "Target exercise not found in this level".to_string())?;

            let original = content.exercises[idx].clone();
            let mut updated: Exercise = serde_json::from_value(proposal.updated_item.clone())
                .map_err(|e| format!("Invalid exercise format: {e}"))?;

            // Anti-cheat: exercise type must remain identical (cannot turn MCQ into GuidedActivity)
            if exercise_type_tag(&original) != exercise_type_tag(&updated) {
                return Err(format!(
                    "Cannot change exercise type from '{}' to '{}'",
                    exercise_type_tag(&original),
                    exercise_type_tag(&updated)
                ));
            }

            // Preserve stable ID
            if !original.id().trim().is_empty() {
                set_exercise_id(&mut updated, original.id().to_string());
            }

            validate_exercise(&updated)?;

            if serde_json::to_value(&original).ok() == serde_json::to_value(&updated).ok() {
                return Err("No changes detected in exercise".to_string());
            }

            Ok(CorrectedItem::Exercise {
                index: idx,
                original,
                updated,
            })
        }
        _ => Err(format!(
            "Unsupported target_kind '{}' (expected 'exercise' or 'concept_card')",
            proposal.target_kind
        )),
    }
}

pub struct AuditContext<'a> {
    pub topic_title: &'a str,
    pub topic_description: &'a str,
    pub difficulty: &'a str,
    pub learning_goal: &'a str,
    pub level_title: &'a str,
    pub document_names: &'a [String],
    pub user_request: &'a str,
    pub step_checked: Option<bool>,
    pub proposed_reason: &'a str,
    pub original_item: Value,
    pub updated_item: Value,
}

pub async fn audit_correction_anti_cheat(
    http: &reqwest::Client,
    api_key: &str,
    model_id: &str,
    doc_parts: &[GeminiPartInput],
    ctx: &AuditContext<'_>,
) -> Result<(), String> {
    let doc_rule = if ctx.document_names.is_empty() {
        "No external documents attached; verify against established domain facts.".to_string()
    } else {
        format!(
            "Attached source documents: {}. Verify strictly against the attached documents.",
            ctx.document_names.join(", ")
        )
    };

    let system_prompt = r#"You are a strict Curriculum Quality & Anti-Cheat Auditor for an educational app.
Your job is to decide whether a proposed edit to a level item (exercise or concept card) should be APPROVED or REJECTED.

REJECT ("approved": false) if ANY of the following are true:
1. CHEATING / RIGGING: The original item was already factually accurate and well-formed, and the user is trying to force their wrong guess to be marked correct, change the answer key to a factually wrong answer, make all options trivially obvious/same, or lower the difficulty to bypass learning.
2. FACTUAL ERROR: The proposed item has a factual mistake, wrong answer key, contradicts the topic or attached source documents, or introduces ambiguity (e.g., two equally valid choices in a single-choice question).
3. OFF-TOPIC: The proposed edit changes the item to something unrelated to the topic/level learning goal.

APPROVE ("approved": true) ONLY if:
1. There was a genuine factual error, wrong answer key, broken/ambiguous wording, duplicate/missing choices, or pedagogical defect in the ORIGINAL item (or a valid factual/clarity fix to a concept card), AND
2. The PROPOSED item is 100% factually accurate, unambiguous, well-structured, and preserves appropriate educational rigor.

Return ONLY valid JSON:
{
  "approved": true | false,
  "reason": "1-2 concise sentences explaining why it was approved or rejected."
}"#;

    let user_prompt = format!(
        "Topic: \"{}\" ({})\nDescription: {}\nLearning Goal: {}\nLevel: \"{}\"\n{}\nLearner's Step Already Checked: {:?}\nLearner's Message: \"{}\"\nTutor's Stated Reason for Edit: \"{}\"\n\nORIGINAL ITEM:\n{}\n\nPROPOSED ITEM:\n{}",
        ctx.topic_title,
        ctx.difficulty,
        ctx.topic_description,
        ctx.learning_goal,
        ctx.level_title,
        doc_rule,
        ctx.step_checked,
        ctx.user_request,
        ctx.proposed_reason,
        serde_json::to_string_pretty(&ctx.original_item).unwrap_or_default(),
        serde_json::to_string_pretty(&ctx.updated_item).unwrap_or_default(),
    );

    let turns = vec![ChatTurn {
        role: "user".to_string(),
        text: user_prompt,
    }];

    let verdict: CorrectionAuditVerdict = chat_json_with_context_parts(
        http,
        api_key,
        model_id,
        system_prompt,
        &turns,
        doc_parts,
    )
    .await
    .map_err(|e| format!("Verification check failed: {e}"))?;

    if verdict.approved {
        Ok(())
    } else {
        let msg = if verdict.reason.trim().is_empty() {
            "The proposed change did not pass validity and anti-cheat verification.".to_string()
        } else {
            verdict.reason.trim().to_string()
        };
        Err(msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_level_content() -> LevelContentJson {
        LevelContentJson {
            concept_cards: vec![ConceptCard {
                id: "c1".to_string(),
                title: "Ownership".to_string(),
                body: "Each value has a single owner.".to_string(),
                key_takeaway: "One owner at a time.".to_string(),
                mnemonic: None,
                example: None,
            }],
            exercises: vec![
                Exercise::MultipleChoice {
                    id: "ex1".to_string(),
                    prompt: "What happens on `let s2 = s1;` for a String?".to_string(),
                    options: vec![
                        "s1 is moved to s2".to_string(),
                        "s1 is copied deeply".to_string(),
                        "Both are invalid".to_string(),
                    ],
                    correct_index: 0,
                    explanation: "String does not implement Copy.".to_string(),
                    misconception_note: String::new(),
                    hint: None,
                },
                Exercise::FillBlank {
                    id: "ex2".to_string(),
                    prompt: "Complete the rule".to_string(),
                    sentence_parts: vec!["A value can have ".to_string(), " owner.".to_string()],
                    correct_answers: vec!["one".to_string()],
                    word_bank: vec!["one".to_string(), "two".to_string()],
                    explanation: String::new(),
                    misconception_note: String::new(),
                    hint: None,
                },
            ],
        }
    }

    #[test]
    fn rejects_exercise_type_change_anti_cheat() {
        let content = sample_level_content();
        let proposal = LevelCorrectionProposal {
            target_kind: "exercise".to_string(),
            target_id: Some("ex1".to_string()),
            target_index: None,
            reason: "Turn into guided activity".to_string(),
            updated_item: json!({
                "type": "guided_activity",
                "id": "ex1",
                "prompt": "Just click done",
                "instruction": "Click done",
                "steps": ["Click done"]
            }),
        };

        let err = prepare_and_validate_correction(&content, &proposal, None, None, None)
            .unwrap_err();
        assert!(err.contains("Cannot change exercise type"));
    }

    #[test]
    fn rejects_duplicate_or_oob_multiple_choice_options() {
        let content = sample_level_content();
        let dup_proposal = LevelCorrectionProposal {
            target_kind: "exercise".to_string(),
            target_id: Some("ex1".to_string()),
            target_index: None,
            reason: "Fix options".to_string(),
            updated_item: json!({
                "type": "multiple_choice",
                "prompt": "What happens?",
                "options": ["Moved", "moved", "Copied"],
                "correct_index": 0
            }),
        };
        assert!(prepare_and_validate_correction(&content, &dup_proposal, None, None, None).is_err());

        let oob_proposal = LevelCorrectionProposal {
            target_kind: "exercise".to_string(),
            target_id: Some("ex1".to_string()),
            target_index: None,
            reason: "Fix options".to_string(),
            updated_item: json!({
                "type": "multiple_choice",
                "prompt": "What happens?",
                "options": ["Moved", "Copied"],
                "correct_index": 2
            }),
        };
        assert!(prepare_and_validate_correction(&content, &oob_proposal, None, None, None).is_err());
    }

    #[test]
    fn rejects_fill_blank_when_answer_missing_from_word_bank() {
        let content = sample_level_content();
        let proposal = LevelCorrectionProposal {
            target_kind: "exercise".to_string(),
            target_id: Some("ex2".to_string()),
            target_index: None,
            reason: "Fix blank".to_string(),
            updated_item: json!({
                "type": "fill_blank",
                "prompt": "Complete the rule",
                "sentence_parts": ["A value can have ", " owner."],
                "correct_answers": ["single"],
                "word_bank": ["one", "two"]
            }),
        };
        let err = prepare_and_validate_correction(&content, &proposal, None, None, None)
            .unwrap_err();
        assert!(err.contains("word_bank"));
    }

    #[test]
    fn accepts_valid_correction_and_preserves_id() {
        let mut content = sample_level_content();
        let proposal = LevelCorrectionProposal {
            target_kind: "exercise".to_string(),
            target_id: Some("ex1".to_string()),
            target_index: None,
            reason: "Clarify third option".to_string(),
            updated_item: json!({
                "type": "multiple_choice",
                "id": "tampered-id",
                "prompt": "What happens on `let s2 = s1;` for a String?",
                "options": [
                    "Ownership moves from s1 to s2",
                    "s1 is deeply cloned automatically",
                    "Both s1 and s2 remain valid"
                ],
                "correct_index": 0,
                "explanation": "String moves ownership on assignment."
            }),
        };

        let resolved = prepare_and_validate_correction(&content, &proposal, None, None, None)
            .expect("valid correction should pass");
        assert_eq!(resolved.target_id(), "ex1");
        resolved.apply_to(&mut content);
        match &content.exercises[0] {
            Exercise::MultipleChoice { id, options, .. } => {
                assert_eq!(id, "ex1");
                assert_eq!(options[0], "Ownership moves from s1 to s2");
            }
            _ => panic!("expected MultipleChoice"),
        }
    }
}
