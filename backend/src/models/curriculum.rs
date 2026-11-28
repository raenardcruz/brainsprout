use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConceptCard {
    #[serde(default)]
    pub id: String,
    pub title: String,
    #[serde(
        default,
        alias = "content",
        alias = "text",
        alias = "description",
        alias = "explanation"
    )]
    pub body: String,
    #[serde(default, alias = "takeaway")]
    pub key_takeaway: String,
    #[serde(default)]
    pub mnemonic: Option<String>,
    #[serde(default)]
    pub example: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchPair {
    pub left: String,
    pub right: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Exercise {
    MultipleChoice {
        #[serde(default)]
        id: String,
        #[serde(alias = "question", alias = "instruction")]
        prompt: String,
        #[serde(alias = "choices")]
        options: Vec<String>,
        #[serde(alias = "answer_index")]
        correct_index: usize,
        #[serde(default)]
        explanation: String,
        #[serde(default)]
        misconception_note: String,
        #[serde(default)]
        hint: Option<String>,
    },
    FillBlank {
        #[serde(default)]
        id: String,
        #[serde(alias = "question", alias = "instruction")]
        prompt: String,
        #[serde(alias = "parts")]
        sentence_parts: Vec<String>,
        #[serde(alias = "answers")]
        correct_answers: Vec<String>,
        word_bank: Vec<String>,
        #[serde(default)]
        explanation: String,
        #[serde(default)]
        misconception_note: String,
        #[serde(default)]
        hint: Option<String>,
    },
    MatchPairs {
        #[serde(default)]
        id: String,
        #[serde(alias = "question", alias = "instruction")]
        prompt: String,
        pairs: Vec<MatchPair>,
        #[serde(default)]
        explanation: String,
        #[serde(default)]
        misconception_note: String,
        #[serde(default)]
        hint: Option<String>,
    },
    OrderSequence {
        #[serde(default)]
        id: String,
        #[serde(alias = "question", alias = "instruction")]
        prompt: String,
        #[serde(alias = "steps", alias = "sequence")]
        items: Vec<String>,
        #[serde(default)]
        explanation: String,
        #[serde(default)]
        misconception_note: String,
        #[serde(default)]
        hint: Option<String>,
    },
    TrueFalseSpot {
        #[serde(default)]
        id: String,
        #[serde(alias = "question", alias = "instruction")]
        prompt: String,
        #[serde(alias = "claim")]
        statement: String,
        is_true: bool,
        #[serde(default)]
        flawed_segment: Option<String>,
        #[serde(default)]
        correction: Option<String>,
        #[serde(default)]
        explanation: String,
        #[serde(default)]
        misconception_note: String,
        #[serde(default)]
        hint: Option<String>,
    },
    #[serde(
        alias = "activity",
        alias = "hands_on",
        alias = "practical_activity",
        alias = "coding_exercise"
    )]
    GuidedActivity {
        #[serde(default)]
        id: String,
        #[serde(alias = "question", alias = "title")]
        prompt: String,
        #[serde(default, alias = "activity_type")]
        category: String,
        #[serde(default, alias = "instructions", alias = "task", alias = "description")]
        instruction: String,
        #[serde(default, alias = "checklist", alias = "action_steps")]
        steps: Vec<String>,
        #[serde(default, alias = "starter", alias = "code_snippet", alias = "snippet")]
        starter_code: Option<String>,
        #[serde(default, alias = "code_language")]
        language: Option<String>,
        #[serde(
            default,
            alias = "success_criteria",
            alias = "expected_outcome",
            alias = "goal"
        )]
        expected_output: Option<String>,
        #[serde(default, alias = "duration", alias = "estimated_time")]
        estimated_minutes: Option<u32>,
        #[serde(default, alias = "takeaway")]
        explanation: String,
        #[serde(default)]
        misconception_note: String,
        #[serde(default)]
        hint: Option<String>,
    },
}

impl Exercise {
    pub fn id(&self) -> &str {
        match self {
            Exercise::MultipleChoice { id, .. }
            | Exercise::FillBlank { id, .. }
            | Exercise::MatchPairs { id, .. }
            | Exercise::OrderSequence { id, .. }
            | Exercise::TrueFalseSpot { id, .. }
            | Exercise::GuidedActivity { id, .. } => id,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelContentJson {
    #[serde(default)]
    pub concept_cards: Vec<ConceptCard>,
    #[serde(default)]
    pub exercises: Vec<Exercise>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedLevelSpec {
    pub order_index: i32,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default = "default_level_type")]
    pub level_type: String,
    #[serde(default = "default_xp_reward")]
    pub xp_reward: i32,
    #[serde(default)]
    pub needs_image: bool,
    #[serde(default)]
    pub image_prompt: Option<String>,
    pub content: LevelContentJson,
}

fn default_level_type() -> String {
    "lesson".to_string()
}

fn default_xp_reward() -> i32 {
    20
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitOutlineLevelStub {
    pub order_index: i32,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default = "default_level_type")]
    pub level_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitOutline {
    pub order_index: i32,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_color_theme")]
    pub color_theme: String,
    #[serde(default)]
    pub learning_objectives: Vec<String>,
    #[serde(default)]
    pub level_titles: Vec<UnitOutlineLevelStub>,
}

fn default_color_theme() -> String {
    "green".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stage1CourseResponse {
    pub title: String,
    pub description: String,
    #[serde(default = "default_emoji")]
    pub icon_emoji: String,
    #[serde(default = "default_accent")]
    pub accent_color: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub units_outline: Vec<UnitOutline>,
    pub unit_1_levels: Vec<GeneratedLevelSpec>,
}

fn default_emoji() -> String {
    "🌱".to_string()
}

fn default_accent() -> String {
    "#58CC02".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stage2UnitResponse {
    pub levels: Vec<GeneratedLevelSpec>,
}

/// Strips accidental ```json ... ``` markdown fences around LLM output.
pub fn strip_json_fences(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(after_ticks) = trimmed.strip_prefix("```") {
        let body = if let Some(newline_idx) = after_ticks.find('\n') {
            let lang = after_ticks[..newline_idx].trim();
            if lang.is_empty() || lang.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                &after_ticks[newline_idx + 1..]
            } else {
                after_ticks
            }
        } else {
            after_ticks
        };
        let without_end = body.trim().strip_suffix("```").unwrap_or(body);
        return without_end.trim().to_string();
    }
    trimmed.to_string()
}

/// Server-side enforcement of max generated images per unit to reserve token cost.
pub fn enforce_image_budget(levels: &mut [GeneratedLevelSpec], max_per_unit: usize) {
    let mut kept = 0usize;
    for lvl in levels.iter_mut() {
        let valid_prompt = lvl
            .image_prompt
            .as_ref()
            .map(|p| !p.trim().is_empty())
            .unwrap_or(false);

        if lvl.needs_image && valid_prompt && kept < max_per_unit {
            kept += 1;
        } else {
            lvl.needs_image = false;
            lvl.image_prompt = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_fences_handles_json_block() {
        let input = "```json\n{\"a\": 1}\n```";
        assert_eq!(strip_json_fences(input), "{\"a\": 1}");
        assert_eq!(strip_json_fences("{\"a\": 1}"), "{\"a\": 1}");
    }

    #[test]
    fn parses_all_five_exercise_types() {
        let json = r#"{
            "concept_cards": [
                {
                    "id": "c1",
                    "title": "Ownership Basics",
                    "body": "Each value in Rust has one owner.",
                    "key_takeaway": "Moving transfers ownership.",
                    "mnemonic": "One key per house",
                    "example": "let s2 = s1;"
                }
            ],
            "exercises": [
                {
                    "type": "multiple_choice",
                    "id": "e1",
                    "prompt": "What happens when s1 is assigned to s2?",
                    "options": ["Copy", "Move", "Clone", "Drop"],
                    "correct_index": 1,
                    "explanation": "String is moved so s1 cannot be used afterward.",
                    "misconception_note": "Unlike i32, String does not implement Copy."
                },
                {
                    "type": "fill_blank",
                    "id": "e2",
                    "prompt": "Complete the rule",
                    "sentence_parts": ["A value can have only ", " owner at a time."],
                    "correct_answers": ["one"],
                    "word_bank": ["one", "two", "shared"],
                    "explanation": "Single ownership prevents double frees."
                },
                {
                    "type": "match_pairs",
                    "id": "e3",
                    "prompt": "Match concepts",
                    "pairs": [{"left": "&T", "right": "Shared borrow"}, {"left": "&mut T", "right": "Exclusive borrow"}],
                    "explanation": "Shared borrows allow multiple readers."
                },
                {
                    "type": "order_sequence",
                    "id": "e4",
                    "prompt": "Order lifecycle steps",
                    "items": ["Allocate", "Use", "Drop"],
                    "explanation": "RAII drops values when scope ends."
                },
                {
                    "type": "true_false_spot",
                    "id": "e5",
                    "prompt": "Evaluate statement",
                    "statement": "You can have two active &mut references to the same value simultaneously.",
                    "is_true": false,
                    "flawed_segment": "two active &mut references",
                    "correction": "only one active &mut reference",
                    "explanation": "Rust enforces aliasing XOR mutability."
                }
            ]
        }"#;

        let parsed: LevelContentJson = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.concept_cards.len(), 1);
        assert_eq!(parsed.exercises.len(), 5);
        assert_eq!(parsed.exercises[2].id(), "e3");
    }

    #[test]
    fn enforces_image_budget_cap() {
        let dummy = LevelContentJson {
            concept_cards: vec![],
            exercises: vec![],
        };
        let mut levels = vec![
            GeneratedLevelSpec {
                order_index: 1,
                title: "L1".into(),
                subtitle: "".into(),
                level_type: "lesson".into(),
                xp_reward: 20,
                needs_image: true,
                image_prompt: Some("diagram 1".into()),
                content: dummy.clone(),
            },
            GeneratedLevelSpec {
                order_index: 2,
                title: "L2".into(),
                subtitle: "".into(),
                level_type: "lesson".into(),
                xp_reward: 20,
                needs_image: true,
                image_prompt: Some("diagram 2".into()),
                content: dummy.clone(),
            },
            GeneratedLevelSpec {
                order_index: 3,
                title: "L3".into(),
                subtitle: "".into(),
                level_type: "practice".into(),
                xp_reward: 25,
                needs_image: true,
                image_prompt: Some("diagram 3".into()),
                content: dummy,
            },
        ];

        enforce_image_budget(&mut levels, 1);
        assert!(levels[0].needs_image);
        assert!(!levels[1].needs_image);
        assert!(levels[1].image_prompt.is_none());
        assert!(!levels[2].needs_image);
    }

    #[test]
    fn concept_card_accepts_common_llm_field_aliases() {
        let json = r#"{
            "concept_cards": [
                {
                    "title": "Alias Card",
                    "content": "Uses content instead of body",
                    "takeaway": "Still parses cleanly"
                },
                {
                    "title": "Description Card",
                    "description": "Uses description instead of body"
                }
            ],
            "exercises": []
        }"#;
        let parsed: LevelContentJson = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.concept_cards.len(), 2);
        assert_eq!(parsed.concept_cards[0].body, "Uses content instead of body");
        assert_eq!(parsed.concept_cards[0].key_takeaway, "Still parses cleanly");
        assert_eq!(parsed.concept_cards[1].body, "Uses description instead of body");
    }

    #[test]
    fn strip_fences_handles_uppercase_and_unclosed_fences() {
        assert_eq!(strip_json_fences("```JSON\n{\"ok\": true}\n```"), "{\"ok\": true}");
        assert_eq!(strip_json_fences("```json\n{\"ok\": true}"), "{\"ok\": true}");
        assert_eq!(strip_json_fences("```\n{\"ok\": true}"), "{\"ok\": true}");
    }

    #[test]
    fn parses_guided_activity_canonical_and_aliases() {
        let canonical = r#"{
            "type": "guided_activity",
            "id": "u1_l1_a1",
            "prompt": "Build a FizzBuzz Loop",
            "category": "programming",
            "instruction": "Write a function that prints numbers 1 to 15.",
            "steps": ["Loop from 1 to 15", "Check divisibility by 3 and 5"],
            "starter_code": "fn main() {\n  // TODO\n}",
            "language": "rust",
            "expected_output": "1, 2, Fizz, 4, Buzz...",
            "estimated_minutes": 10,
            "explanation": "Modulo checks let you branch cleanly.",
            "misconception_note": "Check 15 before 3 or 5.",
            "hint": "Use match or if/else if."
        }"#;
        let parsed: Exercise = serde_json::from_str(canonical).unwrap();
        assert_eq!(parsed.id(), "u1_l1_a1");
        match parsed {
            Exercise::GuidedActivity {
                category,
                steps,
                language,
                estimated_minutes,
                ..
            } => {
                assert_eq!(category, "programming");
                assert_eq!(steps.len(), 2);
                assert_eq!(language.as_deref(), Some("rust"));
                assert_eq!(estimated_minutes, Some(10));
            }
            _ => panic!("Expected GuidedActivity"),
        }

        let aliased = r#"{
            "type": "coding_exercise",
            "id": "u1_l2_a2",
            "title": "Practice Squats",
            "activity_type": "exercise",
            "instructions": "Perform 3 sets of 10 bodyweight squats.",
            "checklist": ["Feet shoulder-width apart", "Keep chest up"],
            "code_snippet": "3 x 10 reps",
            "code_language": "text",
            "success_criteria": "Controlled depth on every rep",
            "duration": 5,
            "takeaway": "Builds lower-body stability."
        }"#;
        let parsed_alias: Exercise = serde_json::from_str(aliased).unwrap();
        assert_eq!(parsed_alias.id(), "u1_l2_a2");
        match parsed_alias {
            Exercise::GuidedActivity {
                prompt,
                category,
                instruction,
                steps,
                starter_code,
                expected_output,
                estimated_minutes,
                explanation,
                ..
            } => {
                assert_eq!(prompt, "Practice Squats");
                assert_eq!(category, "exercise");
                assert_eq!(instruction, "Perform 3 sets of 10 bodyweight squats.");
                assert_eq!(steps.len(), 2);
                assert_eq!(starter_code.as_deref(), Some("3 x 10 reps"));
                assert_eq!(
                    expected_output.as_deref(),
                    Some("Controlled depth on every rep")
                );
                assert_eq!(estimated_minutes, Some(5));
                assert_eq!(explanation, "Builds lower-body stability.");
            }
            _ => panic!("Expected GuidedActivity from alias"),
        }
    }
}
