use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MediaAttachment {
    /// "image" | "audio" | "video" | "code"
    pub kind: String,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub caption: Option<String>,
    #[serde(default)]
    pub alt: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentBlock {
    Heading {
        #[serde(default)]
        id: String,
        text: String,
        #[serde(default = "default_heading_level")]
        level: u8,
    },
    Text {
        #[serde(default)]
        id: String,
        content: String,
    },
    Code {
        #[serde(default)]
        id: String,
        code: String,
        #[serde(default = "default_code_lang")]
        language: String,
        #[serde(default)]
        filename: Option<String>,
        #[serde(default)]
        caption: Option<String>,
    },
    Image {
        #[serde(default)]
        id: String,
        url: String,
        #[serde(default)]
        alt: Option<String>,
        #[serde(default)]
        caption: Option<String>,
    },
    Audio {
        #[serde(default)]
        id: String,
        url: String,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        caption: Option<String>,
    },
    Video {
        #[serde(default)]
        id: String,
        url: String,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        caption: Option<String>,
        #[serde(default)]
        provider: Option<String>,
    },
    Callout {
        #[serde(default)]
        id: String,
        /// "takeaway" | "mnemonic" | "tip" | "warning" | "example"
        #[serde(default = "default_callout_variant")]
        variant: String,
        #[serde(default)]
        title: Option<String>,
        content: String,
    },
    Divider {
        #[serde(default)]
        id: String,
    },
}

fn default_heading_level() -> u8 {
    2
}

fn default_code_lang() -> String {
    "text".to_string()
}

fn default_callout_variant() -> String {
    "takeaway".to_string()
}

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
    #[serde(default)]
    pub blocks: Vec<ContentBlock>,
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
        #[serde(default)]
        media: Option<MediaAttachment>,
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
        #[serde(default)]
        media: Option<MediaAttachment>,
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
        #[serde(default)]
        media: Option<MediaAttachment>,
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
        #[serde(default)]
        media: Option<MediaAttachment>,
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
        #[serde(default)]
        media: Option<MediaAttachment>,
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
        #[serde(default)]
        media: Option<MediaAttachment>,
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

use crate::models::a2ui::LevelCorrectionProposal;

#[derive(Debug, Clone)]
pub struct PreparedLevelCorrection {
    pub target_kind: String,
    pub original_json: serde_json::Value,
    pub updated_json: serde_json::Value,
    pub updated_content: LevelContentJson,
    pub reason: String,
}

fn has_unique_non_empty(items: &[String]) -> bool {
    let mut seen = std::collections::HashSet::new();
    for item in items {
        let norm = item.trim().to_ascii_lowercase();
        if norm.is_empty() || !seen.insert(norm) {
            return false;
        }
    }
    true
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

pub fn validate_exercise(ex: &Exercise) -> Result<(), String> {
    match ex {
        Exercise::MultipleChoice {
            prompt,
            options,
            correct_index,
            explanation,
            ..
        } => {
            if prompt.trim().is_empty() {
                return Err("Multiple choice prompt cannot be empty".to_string());
            }
            if options.len() < 2 || options.len() > 6 {
                return Err("Multiple choice must have between 2 and 6 options".to_string());
            }
            if !has_unique_non_empty(options) {
                return Err("Multiple choice options must all be non-empty and distinct".to_string());
            }
            if *correct_index >= options.len() {
                return Err("Multiple choice correct_index is out of bounds".to_string());
            }
            if explanation.trim().is_empty() {
                return Err("Multiple choice explanation cannot be empty".to_string());
            }
        }
        Exercise::FillBlank {
            prompt,
            sentence_parts,
            correct_answers,
            word_bank,
            explanation,
            ..
        } => {
            if prompt.trim().is_empty() {
                return Err("Fill-in-the-blank prompt cannot be empty".to_string());
            }
            if correct_answers.is_empty() {
                return Err("Fill-in-the-blank must have at least one answer".to_string());
            }
            if sentence_parts.len() != correct_answers.len() + 1 {
                return Err(
                    "Fill-in-the-blank sentence_parts length must equal correct_answers + 1"
                        .to_string(),
                );
            }
            if correct_answers.iter().any(|a| a.trim().is_empty()) {
                return Err("Fill-in-the-blank correct_answers cannot contain empty values".to_string());
            }
            if word_bank.iter().any(|w| w.trim().is_empty()) || word_bank.len() < correct_answers.len() {
                return Err("Fill-in-the-blank word_bank is invalid".to_string());
            }
            for ans in correct_answers {
                let norm = ans.trim().to_ascii_lowercase();
                if !word_bank.iter().any(|w| w.trim().to_ascii_lowercase() == norm) {
                    return Err(format!(
                        "Fill-in-the-blank answer '{}' must be present in word_bank",
                        ans
                    ));
                }
            }
            if explanation.trim().is_empty() {
                return Err("Fill-in-the-blank explanation cannot be empty".to_string());
            }
        }
        Exercise::MatchPairs {
            prompt,
            pairs,
            explanation,
            ..
        } => {
            if prompt.trim().is_empty() {
                return Err("Match pairs prompt cannot be empty".to_string());
            }
            if pairs.len() < 2 {
                return Err("Match pairs must have at least 2 pairs".to_string());
            }
            let lefts: Vec<String> = pairs.iter().map(|p| p.left.clone()).collect();
            let rights: Vec<String> = pairs.iter().map(|p| p.right.clone()).collect();
            if !has_unique_non_empty(&lefts) || !has_unique_non_empty(&rights) {
                return Err("Match pairs items must be non-empty and distinct on each side".to_string());
            }
            if explanation.trim().is_empty() {
                return Err("Match pairs explanation cannot be empty".to_string());
            }
        }
        Exercise::OrderSequence {
            prompt,
            items,
            explanation,
            ..
        } => {
            if prompt.trim().is_empty() {
                return Err("Order sequence prompt cannot be empty".to_string());
            }
            if items.len() < 2 || !has_unique_non_empty(items) {
                return Err("Order sequence must have at least 2 distinct non-empty items".to_string());
            }
            if explanation.trim().is_empty() {
                return Err("Order sequence explanation cannot be empty".to_string());
            }
        }
        Exercise::TrueFalseSpot {
            prompt,
            statement,
            is_true,
            flawed_segment,
            correction,
            explanation,
            ..
        } => {
            if prompt.trim().is_empty() || statement.trim().is_empty() {
                return Err("True/False prompt and statement cannot be empty".to_string());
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
                        "False statements must include both flawed_segment and correction"
                            .to_string(),
                    );
                }
            }
            if explanation.trim().is_empty() {
                return Err("True/False explanation cannot be empty".to_string());
            }
        }
        Exercise::GuidedActivity {
            prompt,
            instruction,
            explanation,
            ..
        } => {
            if prompt.trim().is_empty() || instruction.trim().is_empty() {
                return Err("Guided activity prompt and instruction cannot be empty".to_string());
            }
            if explanation.trim().is_empty() {
                return Err("Guided activity explanation cannot be empty".to_string());
            }
        }
    }
    Ok(())
}

pub fn validate_concept_card(card: &ConceptCard) -> Result<(), String> {
    if card.title.trim().is_empty() {
        return Err("Concept card title cannot be empty".to_string());
    }
    let has_blocks = card.blocks.iter().any(|b| match b {
        ContentBlock::Heading { text, .. } => !text.trim().is_empty(),
        ContentBlock::Text { content, .. } => !content.trim().is_empty(),
        ContentBlock::Code { code, .. } => !code.trim().is_empty(),
        ContentBlock::Image { url, .. }
        | ContentBlock::Audio { url, .. }
        | ContentBlock::Video { url, .. } => !url.trim().is_empty(),
        ContentBlock::Callout { content, .. } => !content.trim().is_empty(),
        ContentBlock::Divider { .. } => false,
    });
    if card.body.trim().is_empty() && !has_blocks {
        return Err("Concept card must have body text or at least one content block".to_string());
    }
    if card.key_takeaway.trim().is_empty() && !has_blocks {
        return Err("Concept card key_takeaway cannot be empty".to_string());
    }
    Ok(())
}

fn next_short_id(prefix: &str) -> String {
    let raw = Uuid::new_v4().to_string();
    format!("{prefix}_{}", &raw[..8])
}

fn block_id_mut(block: &mut ContentBlock) -> &mut String {
    match block {
        ContentBlock::Heading { id, .. }
        | ContentBlock::Text { id, .. }
        | ContentBlock::Code { id, .. }
        | ContentBlock::Image { id, .. }
        | ContentBlock::Audio { id, .. }
        | ContentBlock::Video { id, .. }
        | ContentBlock::Callout { id, .. }
        | ContentBlock::Divider { id } => id,
    }
}

pub fn normalize_concept_card(card: &mut ConceptCard) {
    if card.id.trim().is_empty() {
        card.id = next_short_id("card");
    }

    if card.blocks.is_empty() {
        if !card.body.trim().is_empty() {
            card.blocks.push(ContentBlock::Text {
                id: next_short_id("blk"),
                content: card.body.trim().to_string(),
            });
        }
        if !card.key_takeaway.trim().is_empty() {
            card.blocks.push(ContentBlock::Callout {
                id: next_short_id("blk"),
                variant: "takeaway".to_string(),
                title: Some("Key Takeaway".to_string()),
                content: card.key_takeaway.trim().to_string(),
            });
        }
        if let Some(ref m) = card.mnemonic {
            if !m.trim().is_empty() {
                card.blocks.push(ContentBlock::Callout {
                    id: next_short_id("blk"),
                    variant: "mnemonic".to_string(),
                    title: Some("Memory Hook".to_string()),
                    content: m.trim().to_string(),
                });
            }
        }
        if let Some(ref ex) = card.example {
            if !ex.trim().is_empty() {
                card.blocks.push(ContentBlock::Code {
                    id: next_short_id("blk"),
                    code: ex.trim().to_string(),
                    language: "text".to_string(),
                    filename: None,
                    caption: Some("Example".to_string()),
                });
            }
        }
    } else {
        for blk in &mut card.blocks {
            let id_slot = block_id_mut(blk);
            if id_slot.trim().is_empty() {
                *id_slot = next_short_id("blk");
            }
        }

        // Sync legacy summary fields for AI Tutor & backward compatibility
        if card.body.trim().is_empty() {
            let text_parts: Vec<String> = card
                .blocks
                .iter()
                .filter_map(|b| match b {
                    ContentBlock::Heading { text, .. } => Some(text.trim().to_string()),
                    ContentBlock::Text { content, .. } => Some(content.trim().to_string()),
                    ContentBlock::Callout { variant, content, .. }
                        if variant != "takeaway" && variant != "mnemonic" =>
                    {
                        Some(content.trim().to_string())
                    }
                    _ => None,
                })
                .filter(|s| !s.is_empty())
                .collect();
            if !text_parts.is_empty() {
                card.body = text_parts.join("\n\n");
            } else {
                card.body = card.title.clone();
            }
        }

        if card.key_takeaway.trim().is_empty() {
            let takeaway = card.blocks.iter().find_map(|b| match b {
                ContentBlock::Callout {
                    variant, content, ..
                } if variant == "takeaway" && !content.trim().is_empty() => {
                    Some(content.trim().to_string())
                }
                _ => None,
            });
            card.key_takeaway = takeaway.unwrap_or_else(|| card.title.clone());
        }
    }
}

pub fn normalize_level_content(content: &mut LevelContentJson) {
    for (idx, card) in content.concept_cards.iter_mut().enumerate() {
        if card.id.trim().is_empty() {
            card.id = format!("c{}", idx + 1);
        }
        normalize_concept_card(card);
    }

    for (idx, ex) in content.exercises.iter_mut().enumerate() {
        if ex.id().trim().is_empty() {
            set_exercise_id(ex, format!("ex{}", idx + 1));
        }
    }
}

pub fn resolve_content_media_urls(
    content: &mut LevelContentJson,
    resolve_fn: &dyn Fn(&str) -> String,
) {
    for card in &mut content.concept_cards {
        for blk in &mut card.blocks {
            match blk {
                ContentBlock::Image { url, .. }
                | ContentBlock::Audio { url, .. }
                | ContentBlock::Video { url, .. } => {
                    *url = resolve_fn(url);
                }
                _ => {}
            }
        }
    }
    for ex in &mut content.exercises {
        let media_opt = match ex {
            Exercise::MultipleChoice { media, .. }
            | Exercise::FillBlank { media, .. }
            | Exercise::MatchPairs { media, .. }
            | Exercise::OrderSequence { media, .. }
            | Exercise::TrueFalseSpot { media, .. }
            | Exercise::GuidedActivity { media, .. } => media,
        };
        if let Some(m) = media_opt {
            if let Some(ref mut u) = m.url {
                *u = resolve_fn(u);
            }
        }
    }
}

/// Portable Unified Topic JSON (v2) shared by Quest Path & 3D Island modes,
/// used for both export and import.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortableTopicJson {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_topic_difficulty")]
    pub difficulty: String,
    #[serde(default = "default_emoji")]
    pub icon_emoji: String,
    #[serde(default = "default_accent")]
    pub accent_color: String,
    #[serde(default = "default_biome")]
    pub biome: String,
    #[serde(default)]
    pub learning_goal: String,
    #[serde(default = "default_activity_mode")]
    pub activity_mode: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub units: Vec<PortableUnitJson>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortableUnitJson {
    #[serde(default)]
    pub order_index: i32,
    pub title: String,
    #[serde(default, alias = "summary_content")]
    pub description: String,
    #[serde(default = "default_color_theme")]
    pub color_theme: String,
    #[serde(default = "default_building_type")]
    pub building_type: String,
    #[serde(default)]
    pub learning_objectives: Vec<String>,
    #[serde(default)]
    pub levels: Vec<PortableLevelJson>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortableLevelJson {
    #[serde(default)]
    pub order_index: i32,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default = "default_level_type")]
    pub level_type: String,
    #[serde(default = "default_level_difficulty")]
    pub difficulty: String,
    #[serde(default = "default_xp_reward")]
    pub xp_reward: i32,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub content_json: Option<LevelContentJson>,
    #[serde(default)]
    pub concept_cards: Vec<ConceptCard>,
    #[serde(default)]
    pub exercises: Vec<Exercise>,
}

fn default_schema_version() -> u32 {
    2
}
fn default_topic_difficulty() -> String {
    "beginner".to_string()
}
fn default_biome() -> String {
    "meadow".to_string()
}
fn default_activity_mode() -> String {
    "auto".to_string()
}
fn default_building_type() -> String {
    "hut".to_string()
}
fn default_level_difficulty() -> String {
    "easy".to_string()
}

pub fn validate_and_prepare_correction(
    content: &LevelContentJson,
    proposal: &LevelCorrectionProposal,
) -> Result<PreparedLevelCorrection, String> {
    let kind = proposal.target_kind.trim().to_ascii_lowercase();
    let target_id = proposal
        .target_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if kind == "exercise" {
        let idx = target_id
            .and_then(|tid| content.exercises.iter().position(|e| e.id() == tid))
            .or(proposal.target_index)
            .ok_or_else(|| "Target exercise could not be found in this level".to_string())?;

        let orig = content
            .exercises
            .get(idx)
            .ok_or_else(|| "Target exercise index out of bounds".to_string())?;

        let mut updated: Exercise = serde_json::from_value(proposal.updated_item.clone())
            .map_err(|e| format!("Invalid exercise JSON: {e}"))?;

        if std::mem::discriminant(orig) != std::mem::discriminant(&updated) {
            return Err("Correction cannot change the exercise type".to_string());
        }

        if !orig.id().is_empty() {
            set_exercise_id(&mut updated, orig.id().to_string());
        }

        validate_exercise(&updated)?;

        let orig_val = serde_json::to_value(orig).map_err(|e| e.to_string())?;
        let updated_val = serde_json::to_value(&updated).map_err(|e| e.to_string())?;
        if orig_val == updated_val {
            return Err("Proposed correction makes no changes".to_string());
        }

        let mut next_content = content.clone();
        next_content.exercises[idx] = updated;

        Ok(PreparedLevelCorrection {
            target_kind: "exercise".to_string(),
            original_json: orig_val,
            updated_json: updated_val,
            updated_content: next_content,
            reason: proposal.reason.trim().to_string(),
        })
    } else if kind == "concept_card" || kind == "concept" {
        let idx = target_id
            .and_then(|tid| content.concept_cards.iter().position(|c| c.id == tid))
            .or(proposal.target_index)
            .ok_or_else(|| "Target concept card could not be found in this level".to_string())?;

        let orig = content
            .concept_cards
            .get(idx)
            .ok_or_else(|| "Target concept card index out of bounds".to_string())?;

        let mut updated: ConceptCard = serde_json::from_value(proposal.updated_item.clone())
            .map_err(|e| format!("Invalid concept card JSON: {e}"))?;

        if !orig.id.is_empty() {
            updated.id = orig.id.clone();
        }

        validate_concept_card(&updated)?;

        let orig_val = serde_json::to_value(orig).map_err(|e| e.to_string())?;
        let updated_val = serde_json::to_value(&updated).map_err(|e| e.to_string())?;
        if orig_val == updated_val {
            return Err("Proposed correction makes no changes".to_string());
        }

        let mut next_content = content.clone();
        next_content.concept_cards[idx] = updated;

        Ok(PreparedLevelCorrection {
            target_kind: "concept_card".to_string(),
            original_json: orig_val,
            updated_json: updated_val,
            updated_content: next_content,
            reason: proposal.reason.trim().to_string(),
        })
    } else {
        Err("Correction target_kind must be 'exercise' or 'concept_card'".to_string())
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

    #[test]
    fn normalize_level_content_populates_blocks_and_syncs_summary() {
        let mut content = LevelContentJson {
            concept_cards: vec![
                ConceptCard {
                    id: String::new(),
                    title: "Legacy Card".into(),
                    body: "Body explanation here.".into(),
                    key_takeaway: "Remember this key rule.".into(),
                    mnemonic: Some("Short hook".into()),
                    example: Some("let x = 1;".into()),
                    blocks: vec![],
                },
                ConceptCard {
                    id: "card_blocks".into(),
                    title: "Block Card".into(),
                    body: String::new(),
                    key_takeaway: String::new(),
                    mnemonic: None,
                    example: None,
                    blocks: vec![
                        ContentBlock::Text {
                            id: String::new(),
                            content: "Paragraph from block.".into(),
                        },
                        ContentBlock::Callout {
                            id: String::new(),
                            variant: "takeaway".into(),
                            title: None,
                            content: "Takeaway from block.".into(),
                        },
                    ],
                },
            ],
            exercises: vec![],
        };

        normalize_level_content(&mut content);
        assert_eq!(content.concept_cards[0].id, "c1");
        assert_eq!(content.concept_cards[0].blocks.len(), 4);
        assert_eq!(content.concept_cards[1].body, "Paragraph from block.");
        assert_eq!(content.concept_cards[1].key_takeaway, "Takeaway from block.");
        assert!(validate_concept_card(&content.concept_cards[1]).is_ok());
    }

    #[test]
    fn portable_topic_json_roundtrip() {
        let json = r#"{
            "schema_version": 2,
            "title": "Unified Topic",
            "biome": "alpine",
            "units": [
                {
                    "order_index": 1,
                    "title": "Unit 1",
                    "building_type": "observatory",
                    "levels": [
                        {
                            "order_index": 1,
                            "title": "Lesson 1",
                            "difficulty": "hard",
                            "content_json": {
                                "concept_cards": [{
                                    "id": "c1",
                                    "title": "Card",
                                    "blocks": [{"type": "text", "id": "b1", "content": "Hello"}]
                                }],
                                "exercises": []
                            }
                        }
                    ]
                }
            ]
        }"#;
        let parsed: PortableTopicJson = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.biome, "alpine");
        assert_eq!(parsed.units[0].building_type, "observatory");
        assert_eq!(parsed.units[0].levels[0].difficulty, "hard");
        assert_eq!(
            parsed.units[0].levels[0]
                .content_json
                .as_ref()
                .unwrap()
                .concept_cards[0]
                .blocks
                .len(),
            1
        );
    }
}
