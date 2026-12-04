use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{
        curriculum::{ConceptCard, Exercise, LevelContentJson},
        topic::{LevelRow, TopicDocumentRow, TopicRow, UnitRow},
    },
    services::{
        documents::stored_docs_to_gemini_parts,
        gemini::{chat_json_with_context_parts, resolve_runtime_ai_config, ChatTurn},
        generator::{normalize_tags, sync_topic_tags_tx},
        level_correction::{validate_concept_card, validate_exercise},
    },
    state::AppState,
};

#[derive(Debug, Clone, Deserialize)]
pub struct ImproveHistoryTurn {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct SuggestTopicImprovementRequest {
    pub prompt: String,
    #[serde(default)]
    pub history: Vec<ImproveHistoryTurn>,
    #[serde(default)]
    pub previous_proposal: Option<TopicEditProposal>,
}

#[derive(Debug, Deserialize)]
pub struct ApplyTopicImprovementRequest {
    pub proposal: TopicEditProposal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicMetadataPatch {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub difficulty: Option<String>,
    #[serde(default)]
    pub learning_goal: Option<String>,
    #[serde(default)]
    pub icon_emoji: Option<String>,
    #[serde(default)]
    pub accent_color: Option<String>,
    #[serde(default)]
    pub activity_mode: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewLevelSpec {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default = "default_level_type")]
    pub level_type: String,
    #[serde(default = "default_xp_reward")]
    pub xp_reward: i32,
    pub content_json: LevelContentJson,
}

fn default_level_type() -> String {
    "practice".to_string()
}

fn default_xp_reward() -> i32 {
    25
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitEditOp {
    /// "update" | "add"
    pub action: String,
    #[serde(default)]
    pub unit_id: Option<Uuid>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub color_theme: Option<String>,
    #[serde(default)]
    pub learning_objectives: Option<Vec<String>>,
    #[serde(default)]
    pub levels: Vec<NewLevelSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelEditOp {
    /// "update" | "add"
    pub action: String,
    #[serde(default)]
    pub level_id: Option<Uuid>,
    #[serde(default)]
    pub unit_id: Option<Uuid>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub level_type: Option<String>,
    #[serde(default)]
    pub xp_reward: Option<i32>,
    #[serde(default)]
    pub content_json: Option<LevelContentJson>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicEditProposal {
    pub summary: String,
    #[serde(default)]
    pub rationale: String,
    #[serde(default)]
    pub topic_updates: Option<TopicMetadataPatch>,
    #[serde(default)]
    pub unit_edits: Vec<UnitEditOp>,
    #[serde(default)]
    pub level_edits: Vec<LevelEditOp>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProposedChangePreview {
    pub scope: String,        // "topic" | "unit" | "level"
    pub action: String,       // "update" | "add"
    pub target_label: String, // e.g. "Topic Metadata", "Unit 1: Basics", "Level 2: Practice"
    pub details: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SuggestTopicImprovementResponse {
    pub proposal: TopicEditProposal,
    pub changes: Vec<ProposedChangePreview>,
    pub model: String,
}

#[derive(Debug, Serialize)]
pub struct ApplyTopicImprovementResponse {
    pub ok: bool,
    pub summary: String,
    pub applied_changes: Vec<ProposedChangePreview>,
}

fn ensure_exercise_id(ex: &mut Exercise, fallback_id: &str) {
    let current = ex.id().trim().to_string();
    if !current.is_empty() {
        return;
    }
    match ex {
        Exercise::MultipleChoice { id, .. }
        | Exercise::FillBlank { id, .. }
        | Exercise::MatchPairs { id, .. }
        | Exercise::OrderSequence { id, .. }
        | Exercise::TrueFalseSpot { id, .. }
        | Exercise::GuidedActivity { id, .. } => *id = fallback_id.to_string(),
    }
}

fn exercise_prompt(ex: &Exercise) -> &str {
    match ex {
        Exercise::MultipleChoice { prompt, .. }
        | Exercise::FillBlank { prompt, .. }
        | Exercise::MatchPairs { prompt, .. }
        | Exercise::OrderSequence { prompt, .. }
        | Exercise::TrueFalseSpot { prompt, .. }
        | Exercise::GuidedActivity { prompt, .. } => prompt,
    }
}

fn validate_and_normalize_content(
    content: &mut LevelContentJson,
    prefix: &str,
) -> Result<(), String> {
    if content.concept_cards.is_empty() && content.exercises.is_empty() {
        return Err(
            "Level content must contain at least one concept card or exercise".to_string(),
        );
    }
    for (i, card) in content.concept_cards.iter_mut().enumerate() {
        if card.id.trim().is_empty() {
            card.id = format!("{prefix}_cc_{}", i + 1);
        }
        validate_concept_card(card)?;
    }
    for (i, ex) in content.exercises.iter_mut().enumerate() {
        ensure_exercise_id(ex, &format!("{prefix}_ex_{}", i + 1));
        validate_exercise(ex)?;
    }
    Ok(())
}

fn validate_difficulty(val: &str) -> Result<String, String> {
    let norm = val.trim().to_ascii_lowercase();
    match norm.as_str() {
        "beginner" | "intermediate" | "advanced" => Ok(norm),
        _ => Err(format!(
            "Invalid difficulty \"{val}\": expected beginner, intermediate, or advanced"
        )),
    }
}

fn validate_activity_mode(val: &str) -> Result<String, String> {
    let norm = val.trim().to_ascii_lowercase();
    match norm.as_str() {
        "quiz_only" | "hybrid" | "activity_focused" => Ok(norm),
        _ => Err(format!(
            "Invalid activity_mode \"{val}\": expected quiz_only, hybrid, or activity_focused"
        )),
    }
}

fn validate_level_type(val: &str) -> Result<String, String> {
    let norm = val.trim().to_ascii_lowercase();
    match norm.as_str() {
        "concept" | "practice" | "boss" => Ok(norm),
        _ => Err(format!(
            "Invalid level_type \"{val}\": expected concept, practice, or boss"
        )),
    }
}

fn preview_text_change(field: &str, old_val: &str, new_val: &str) -> String {
    let old_short: String = old_val.trim().chars().take(60).collect();
    let new_short: String = new_val.trim().chars().take(60).collect();
    let old_ell = if old_val.trim().chars().count() > 60 { "..." } else { "" };
    let new_ell = if new_val.trim().chars().count() > 60 { "..." } else { "" };
    format!("{field}: \"{old_short}{old_ell}\" → \"{new_short}{new_ell}\"")
}

pub fn validate_and_preview_proposal(
    topic: &TopicRow,
    current_tags: &[String],
    units: &[UnitRow],
    levels: &[LevelRow],
    proposal: &mut TopicEditProposal,
) -> Result<Vec<ProposedChangePreview>, String> {
    if proposal.summary.trim().is_empty() {
        proposal.summary = "Suggested topic improvements".to_string();
    }

    let unit_map: HashMap<Uuid, &UnitRow> = units.iter().map(|u| (u.id, u)).collect();
    let level_map: HashMap<Uuid, &LevelRow> = levels.iter().map(|l| (l.id, l)).collect();
    let mut changes: Vec<ProposedChangePreview> = Vec::new();

    if let Some(ref mut meta) = proposal.topic_updates {
        let mut details = Vec::new();
        if let Some(ref mut title) = meta.title {
            let trimmed = title.trim().to_string();
            if trimmed.is_empty() {
                return Err("Topic title cannot be empty".to_string());
            }
            if trimmed != topic.title {
                details.push(preview_text_change("Title", &topic.title, &trimmed));
                *title = trimmed;
            } else {
                meta.title = None;
            }
        }
        if let Some(ref mut desc) = meta.description {
            let trimmed = desc.trim().to_string();
            if trimmed.is_empty() {
                return Err("Topic description cannot be empty".to_string());
            }
            if trimmed != topic.description {
                details.push(preview_text_change("Description", &topic.description, &trimmed));
                *desc = trimmed;
            } else {
                meta.description = None;
            }
        }
        if let Some(ref mut diff) = meta.difficulty {
            let norm = validate_difficulty(diff)?;
            if norm != topic.difficulty {
                details.push(format!("Difficulty: {} → {}", topic.difficulty, norm));
                *diff = norm;
            } else {
                meta.difficulty = None;
            }
        }
        if let Some(ref mut goal) = meta.learning_goal {
            let trimmed = goal.trim().to_string();
            if trimmed.is_empty() {
                return Err("Learning goal cannot be empty".to_string());
            }
            if trimmed != topic.learning_goal {
                details.push(preview_text_change(
                    "Learning goal",
                    &topic.learning_goal,
                    &trimmed,
                ));
                *goal = trimmed;
            } else {
                meta.learning_goal = None;
            }
        }
        if let Some(ref mut emoji) = meta.icon_emoji {
            let trimmed = emoji.trim().to_string();
            if trimmed.is_empty() {
                meta.icon_emoji = None;
            } else if trimmed != topic.icon_emoji {
                details.push(format!("Icon: {} → {}", topic.icon_emoji, trimmed));
                *emoji = trimmed;
            } else {
                meta.icon_emoji = None;
            }
        }
        if let Some(ref mut color) = meta.accent_color {
            let trimmed = color.trim().to_string();
            if trimmed.is_empty() {
                meta.accent_color = None;
            } else if trimmed != topic.accent_color {
                details.push(format!("Accent color: {} → {}", topic.accent_color, trimmed));
                *color = trimmed;
            } else {
                meta.accent_color = None;
            }
        }
        if let Some(ref mut mode) = meta.activity_mode {
            let norm = validate_activity_mode(mode)?;
            if norm != topic.activity_mode {
                details.push(format!("Activity mode: {} → {}", topic.activity_mode, norm));
                *mode = norm;
            } else {
                meta.activity_mode = None;
            }
        }
        if let Some(ref mut tags) = meta.tags {
            let norm = normalize_tags(tags);
            if norm != current_tags {
                details.push(format!(
                    "Tags: [{}] → [{}]",
                    current_tags.join(", "),
                    norm.join(", ")
                ));
                *tags = norm;
            } else {
                meta.tags = None;
            }
        }

        if !details.is_empty() {
            changes.push(ProposedChangePreview {
                scope: "topic".to_string(),
                action: "update".to_string(),
                target_label: "Topic Overview".to_string(),
                details,
            });
        } else {
            proposal.topic_updates = None;
        }
    }

    for (u_idx, op) in proposal.unit_edits.iter_mut().enumerate() {
        let action = op.action.trim().to_ascii_lowercase();
        op.action = action.clone();
        match action.as_str() {
            "update" => {
                let uid = op
                    .unit_id
                    .ok_or_else(|| "unit_edits update requires unit_id".to_string())?;
                let existing = unit_map
                    .get(&uid)
                    .ok_or_else(|| format!("Unit {uid} does not belong to this topic"))?;
                let mut details = Vec::new();
                if let Some(ref mut t) = op.title {
                    let trimmed = t.trim().to_string();
                    if trimmed.is_empty() {
                        return Err("Unit title cannot be empty".to_string());
                    }
                    if trimmed != existing.title {
                        details.push(preview_text_change("Title", &existing.title, &trimmed));
                        *t = trimmed;
                    } else {
                        op.title = None;
                    }
                }
                if let Some(ref mut d) = op.description {
                    let trimmed = d.trim().to_string();
                    if trimmed.is_empty() {
                        return Err("Unit description cannot be empty".to_string());
                    }
                    if trimmed != existing.description {
                        details.push(preview_text_change(
                            "Description",
                            &existing.description,
                            &trimmed,
                        ));
                        *d = trimmed;
                    } else {
                        op.description = None;
                    }
                }
                if let Some(ref mut c) = op.color_theme {
                    let trimmed = c.trim().to_ascii_lowercase();
                    if trimmed.is_empty() {
                        op.color_theme = None;
                    } else if trimmed != existing.color_theme {
                        details.push(format!("Theme: {} → {}", existing.color_theme, trimmed));
                        *c = trimmed;
                    } else {
                        op.color_theme = None;
                    }
                }
                if let Some(ref mut objs) = op.learning_objectives {
                    let cleaned: Vec<String> = objs
                        .iter()
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if cleaned.is_empty() {
                        return Err("Unit learning_objectives cannot be empty".to_string());
                    }
                    details.push(format!(
                        "Updated learning objectives ({} item{})",
                        cleaned.len(),
                        if cleaned.len() == 1 { "" } else { "s" }
                    ));
                    *objs = cleaned;
                }
                if !details.is_empty() {
                    changes.push(ProposedChangePreview {
                        scope: "unit".to_string(),
                        action: "update".to_string(),
                        target_label: format!("Unit {}: {}", existing.order_index, existing.title),
                        details,
                    });
                }
            }
            "add" => {
                let title = op
                    .title
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| "Adding a unit requires a non-empty title".to_string())?
                    .to_string();
                op.title = Some(title.clone());
                let mut details = vec![format!("New unit: \"{title}\"")];
                if let Some(ref desc) = op.description {
                    if !desc.trim().is_empty() {
                        details.push(format!("Description: {}", desc.trim()));
                    }
                }
                for (l_idx, lvl) in op.levels.iter_mut().enumerate() {
                    if lvl.title.trim().is_empty() {
                        return Err("New unit level title cannot be empty".to_string());
                    }
                    lvl.level_type = validate_level_type(&lvl.level_type)?;
                    lvl.xp_reward = lvl.xp_reward.clamp(5, 200);
                    validate_and_normalize_content(
                        &mut lvl.content_json,
                        &format!("uadd{}_l{}", u_idx + 1, l_idx + 1),
                    )?;
                }
                if !op.levels.is_empty() {
                    details.push(format!(
                        "Includes {} new level{}: {}",
                        op.levels.len(),
                        if op.levels.len() == 1 { "" } else { "s" },
                        op.levels
                            .iter()
                            .map(|l| l.title.trim())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
                changes.push(ProposedChangePreview {
                    scope: "unit".to_string(),
                    action: "add".to_string(),
                    target_label: format!("New Unit: {title}"),
                    details,
                });
            }
            other => {
                return Err(format!("Unsupported unit_edits action \"{other}\""));
            }
        }
    }

    for (l_idx, op) in proposal.level_edits.iter_mut().enumerate() {
        let action = op.action.trim().to_ascii_lowercase();
        op.action = action.clone();
        match action.as_str() {
            "update" => {
                let lid = op
                    .level_id
                    .ok_or_else(|| "level_edits update requires level_id".to_string())?;
                let existing = level_map
                    .get(&lid)
                    .ok_or_else(|| format!("Level {lid} does not belong to this topic"))?;
                let mut details = Vec::new();
                if let Some(ref mut t) = op.title {
                    let trimmed = t.trim().to_string();
                    if trimmed.is_empty() {
                        return Err("Level title cannot be empty".to_string());
                    }
                    if trimmed != existing.title {
                        details.push(preview_text_change("Title", &existing.title, &trimmed));
                        *t = trimmed;
                    } else {
                        op.title = None;
                    }
                }
                if let Some(ref mut s) = op.subtitle {
                    let trimmed = s.trim().to_string();
                    if trimmed != existing.subtitle {
                        details.push(preview_text_change("Subtitle", &existing.subtitle, &trimmed));
                        *s = trimmed;
                    } else {
                        op.subtitle = None;
                    }
                }
                if let Some(ref mut lt) = op.level_type {
                    let norm = validate_level_type(lt)?;
                    if norm != existing.level_type {
                        details.push(format!("Type: {} → {}", existing.level_type, norm));
                        *lt = norm;
                    } else {
                        op.level_type = None;
                    }
                }
                if let Some(xp) = op.xp_reward {
                    let clamped = xp.clamp(5, 200);
                    if clamped != existing.xp_reward {
                        details.push(format!("XP reward: {} → {}", existing.xp_reward, clamped));
                        op.xp_reward = Some(clamped);
                    } else {
                        op.xp_reward = None;
                    }
                }
                if let Some(ref mut content) = op.content_json {
                    validate_and_normalize_content(content, &format!("ledit{}", l_idx + 1))?;
                    details.push(format!(
                        "Updated content ({} concept card{}, {} exercise{})",
                        content.concept_cards.len(),
                        if content.concept_cards.len() == 1 { "" } else { "s" },
                        content.exercises.len(),
                        if content.exercises.len() == 1 { "" } else { "s" },
                    ));
                }
                if !details.is_empty() {
                    let unit_label = unit_map
                        .get(&existing.unit_id)
                        .map(|u| format!("Unit {} · ", u.order_index))
                        .unwrap_or_default();
                    changes.push(ProposedChangePreview {
                        scope: "level".to_string(),
                        action: "update".to_string(),
                        target_label: format!(
                            "{unit_label}Level {}: {}",
                            existing.order_index, existing.title
                        ),
                        details,
                    });
                }
            }
            "add" => {
                let uid = op
                    .unit_id
                    .ok_or_else(|| "level_edits add requires unit_id".to_string())?;
                let existing_unit = unit_map
                    .get(&uid)
                    .ok_or_else(|| format!("Unit {uid} does not belong to this topic"))?;
                let title = op
                    .title
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| "Adding a level requires a non-empty title".to_string())?
                    .to_string();
                op.title = Some(title.clone());
                let lt = validate_level_type(op.level_type.as_deref().unwrap_or("practice"))?;
                op.level_type = Some(lt.clone());
                op.xp_reward = Some(op.xp_reward.unwrap_or(25).clamp(5, 200));

                let content = op
                    .content_json
                    .as_mut()
                    .ok_or_else(|| "Adding a level requires content_json".to_string())?;
                validate_and_normalize_content(content, &format!("ladd{}", l_idx + 1))?;

                let details = vec![
                    format!("Type: {lt}"),
                    format!(
                        "Includes {} concept card{}, {} exercise{}",
                        content.concept_cards.len(),
                        if content.concept_cards.len() == 1 { "" } else { "s" },
                        content.exercises.len(),
                        if content.exercises.len() == 1 { "" } else { "s" },
                    ),
                ];
                changes.push(ProposedChangePreview {
                    scope: "level".to_string(),
                    action: "add".to_string(),
                    target_label: format!("Unit {} · New Level: {title}", existing_unit.order_index),
                    details,
                });
            }
            other => {
                return Err(format!("Unsupported level_edits action \"{other}\""));
            }
        }
    }

    if changes.is_empty() {
        return Err("No concrete changes were proposed for this prompt. Try being more specific about what you'd like to improve.".to_string());
    }

    Ok(changes)
}

fn build_topic_snapshot_for_prompt(
    topic: &TopicRow,
    tags: &[String],
    units: &[UnitRow],
    levels: &[LevelRow],
) -> String {
    let mut levels_by_unit: HashMap<Uuid, Vec<&LevelRow>> = HashMap::new();
    for lvl in levels {
        levels_by_unit.entry(lvl.unit_id).or_default().push(lvl);
    }

    let mut out = format!(
        "CURRENT TOPIC STATE:\n- Topic ID: {}\n- Title: {}\n- Description: {}\n- Difficulty: {}\n- Learning Goal: {}\n- Activity Mode: {}\n- Icon Emoji: {}\n- Accent Color: {}\n- Tags: [{}]\n\nUNITS & LEVELS:\n",
        topic.id,
        topic.title,
        topic.description,
        topic.difficulty,
        topic.learning_goal,
        topic.activity_mode,
        topic.icon_emoji,
        topic.accent_color,
        tags.join(", ")
    );

    for unit in units {
        out.push_str(&format!(
            "\nUnit {} (unit_id=\"{}\", status=\"{}\", theme=\"{}\"): {}\n  Description: {}\n  Objectives: {}\n",
            unit.order_index,
            unit.id,
            unit.generation_status,
            unit.color_theme,
            unit.title,
            unit.description,
            unit.learning_objectives
        ));
        if let Some(unit_levels) = levels_by_unit.get(&unit.id) {
            for lvl in unit_levels {
                let content_summary = lvl
                    .content_json
                    .as_ref()
                    .and_then(|v| serde_json::from_value::<LevelContentJson>(v.clone()).ok())
                    .map(|c| {
                        let cards: Vec<String> = c
                            .concept_cards
                            .iter()
                            .map(|cc| format!("\"{}\" (id={})", cc.title, cc.id))
                            .collect();
                        let exs: Vec<String> = c
                            .exercises
                            .iter()
                            .map(|ex| {
                                format!(
                                    "{} (id={})",
                                    exercise_prompt(ex).chars().take(60).collect::<String>(),
                                    ex.id()
                                )
                            })
                            .collect();
                        format!(
                            "cards=[{}]; exercises=[{}]",
                            cards.join(", "),
                            exs.join(", ")
                        )
                    })
                    .unwrap_or_else(|| "no content yet".to_string());

                out.push_str(&format!(
                    "  - Level {} (level_id=\"{}\", type=\"{}\", xp={}): {} — {}\n    Content: {}\n",
                    lvl.order_index,
                    lvl.id,
                    lvl.level_type,
                    lvl.xp_reward,
                    lvl.title,
                    lvl.subtitle,
                    content_summary
                ));
            }
        }
    }

    out
}

pub async fn suggest_topic_improvement(
    state: &AppState,
    topic: &TopicRow,
    req: &SuggestTopicImprovementRequest,
) -> Result<SuggestTopicImprovementResponse, AppError> {
    let prompt_trimmed = req.prompt.trim();
    if prompt_trimmed.is_empty() {
        return Err(AppError::BadRequest(
            "Please enter a prompt describing how you want to improve this topic.".to_string(),
        ));
    }

    if topic.generation_status == "generating" {
        return Err(AppError::BadRequest(
            "Topic is still generating. Please wait for generation to finish before improving it."
                .to_string(),
        ));
    }

    let tags: Vec<String> = sqlx::query_scalar(
        "SELECT tg.name FROM topic_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.topic_id = $1 ORDER BY tg.name ASC",
    )
    .bind(topic.id)
    .fetch_all(&state.pool)
    .await?;

    let units: Vec<UnitRow> = sqlx::query_as(
        "SELECT * FROM units WHERE topic_id = $1 ORDER BY order_index ASC",
    )
    .bind(topic.id)
    .fetch_all(&state.pool)
    .await?;

    let levels: Vec<LevelRow> = sqlx::query_as(
        "SELECT * FROM levels WHERE topic_id = $1 ORDER BY order_index ASC",
    )
    .bind(topic.id)
    .fetch_all(&state.pool)
    .await?;

    let docs: Vec<TopicDocumentRow> = sqlx::query_as(
        "SELECT * FROM topic_documents WHERE topic_id = $1 ORDER BY created_at ASC",
    )
    .bind(topic.id)
    .fetch_all(&state.pool)
    .await?;

    let doc_parts = stored_docs_to_gemini_parts(&docs);
    let doc_names: Vec<String> = docs.iter().map(|d| d.filename.clone()).collect();
    let topic_snapshot = build_topic_snapshot_for_prompt(topic, &tags, &units, &levels);

    let grounding_note = if doc_names.is_empty() {
        String::new()
    } else {
        format!(
            "\nThis topic is grounded in uploaded source document(s): {}. Keep all suggested edits faithful to these source documents.\n",
            doc_names.join(", ")
        )
    };

    let system_prompt = format!(
        r#"You are BrainSprout's Curriculum Editor AI. The topic owner wants to improve their existing learning topic.
Your job is to propose a targeted, high-quality, structured edit (TopicEditProposal) that fulfills the owner's prompt so they can review it BEFORE applying.
{grounding_note}
Return ONLY valid JSON matching this exact schema:
{{
  "summary": "1-2 sentence overview of the proposed edit",
  "rationale": "Brief explanation of how this improves the topic per the owner's request",
  "topic_updates": {{
    "title": "optional new title",
    "description": "optional new description",
    "difficulty": "optional: beginner | intermediate | advanced",
    "learning_goal": "optional new learning goal",
    "icon_emoji": "optional new emoji",
    "accent_color": "optional hex color like #10B981",
    "activity_mode": "optional: quiz_only | hybrid | activity_focused",
    "tags": ["optional", "replacement", "tags"]
  }},
  "unit_edits": [
    {{
      "action": "update",
      "unit_id": "<existing unit UUID>",
      "title": "optional",
      "description": "optional",
      "color_theme": "optional: green|blue|purple|gold|coral",
      "learning_objectives": ["optional"]
    }},
    {{
      "action": "add",
      "title": "New Unit Title",
      "description": "What this unit covers",
      "color_theme": "blue",
      "learning_objectives": ["obj 1", "obj 2"],
      "levels": [
        {{
          "title": "Level Title",
          "subtitle": "Short subtitle",
          "level_type": "concept | practice | boss",
          "xp_reward": 25,
          "content_json": {{
            "concept_cards": [
              {{ "id": "cc_1", "title": "...", "body": "...", "key_takeaway": "...", "mnemonic": null, "example": null }}
            ],
            "exercises": [
              {{
                "type": "multiple_choice",
                "id": "ex_1",
                "prompt": "...",
                "options": ["A", "B", "C", "D"],
                "correct_index": 0,
                "explanation": "...",
                "misconception_note": "...",
                "hint": null
              }}
            ]
          }}
        }}
      ]
    }}
  ],
  "level_edits": [
    {{
      "action": "update",
      "level_id": "<existing level UUID>",
      "title": "optional",
      "subtitle": "optional",
      "level_type": "optional: concept|practice|boss",
      "xp_reward": 25,
      "content_json": {{ ... full updated LevelContentJson if editing cards/exercises ... }}
    }},
    {{
      "action": "add",
      "unit_id": "<existing unit UUID>",
      "title": "New Level Title",
      "subtitle": "Short subtitle",
      "level_type": "practice",
      "xp_reward": 25,
      "content_json": {{ ... full LevelContentJson ... }}
    }}
  ]
}}

RULES:
- Only include fields/edits that are actually needed for the owner's prompt. Omit unchanged fields or set topic_updates to null.
- Use exact existing `unit_id` and `level_id` UUIDs from the CURRENT TOPIC STATE below when updating or adding levels to a unit.
- Exercise types allowed in `content_json.exercises`: `multiple_choice`, `fill_blank`, `match_pairs`, `order_sequence`, `true_false_spot`, `guided_activity`.
- For `fill_blank`, `sentence_parts.length` MUST equal `correct_answers.length + 1`, and `word_bank` MUST contain every item in `correct_answers`.
- For `true_false_spot`, if `is_true` is false, provide both `flawed_segment` and `correction`.
- Keep changes focused and practical so they are easy for the owner to review.

{topic_snapshot}"#
    );

    let mut turns: Vec<ChatTurn> = Vec::new();
    for h in &req.history {
        let role = if h.role.eq_ignore_ascii_case("assistant") || h.role.eq_ignore_ascii_case("model") {
            "model".to_string()
        } else {
            "user".to_string()
        };
        if !h.content.trim().is_empty() {
            if turns.is_empty() && role == "model" {
                continue;
            }
            turns.push(ChatTurn {
                role,
                text: h.content.trim().to_string(),
            });
        }
    }

    let user_msg = if let Some(ref prev) = req.previous_proposal {
        let prev_json = serde_json::to_string_pretty(prev).unwrap_or_default();
        format!(
            "Previous suggested edit:\n{prev_json}\n\nOwner's refinement request:\n{prompt_trimmed}"
        )
    } else {
        format!("Owner's improvement request:\n{prompt_trimmed}")
    };

    if let Some(last) = turns.last_mut() {
        if last.role == "user" {
            last.text.push_str("\n\n");
            last.text.push_str(&user_msg);
        } else {
            turns.push(ChatTurn {
                role: "user".to_string(),
                text: user_msg,
            });
        }
    } else {
        turns.push(ChatTurn {
            role: "user".to_string(),
            text: user_msg,
        });
    }

    let ai_cfg = resolve_runtime_ai_config(state).await?;
    let mut proposal: TopicEditProposal = chat_json_with_context_parts(
        &state.http,
        &ai_cfg.api_key,
        &ai_cfg.text_model_id,
        &system_prompt,
        &turns,
        &doc_parts,
    )
    .await?;

    let changes = validate_and_preview_proposal(topic, &tags, &units, &levels, &mut proposal)
        .map_err(AppError::BadRequest)?;

    Ok(SuggestTopicImprovementResponse {
        proposal,
        changes,
        model: ai_cfg.text_model_id,
    })
}

pub async fn apply_topic_improvement(
    state: &AppState,
    topic: &TopicRow,
    mut proposal: TopicEditProposal,
) -> Result<ApplyTopicImprovementResponse, AppError> {
    let tags: Vec<String> = sqlx::query_scalar(
        "SELECT tg.name FROM topic_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.topic_id = $1 ORDER BY tg.name ASC",
    )
    .bind(topic.id)
    .fetch_all(&state.pool)
    .await?;

    let units: Vec<UnitRow> = sqlx::query_as(
        "SELECT * FROM units WHERE topic_id = $1 ORDER BY order_index ASC",
    )
    .bind(topic.id)
    .fetch_all(&state.pool)
    .await?;

    let levels: Vec<LevelRow> = sqlx::query_as(
        "SELECT * FROM levels WHERE topic_id = $1 ORDER BY order_index ASC",
    )
    .bind(topic.id)
    .fetch_all(&state.pool)
    .await?;

    let applied_changes =
        validate_and_preview_proposal(topic, &tags, &units, &levels, &mut proposal)
            .map_err(AppError::BadRequest)?;

    let mut tx = state.pool.begin().await?;

    if let Some(ref meta) = proposal.topic_updates {
        sqlx::query(
            r#"
            UPDATE topics
            SET title = COALESCE($2, title),
                description = COALESCE($3, description),
                difficulty = COALESCE($4, difficulty),
                learning_goal = COALESCE($5, learning_goal),
                icon_emoji = COALESCE($6, icon_emoji),
                accent_color = COALESCE($7, accent_color),
                activity_mode = COALESCE($8, activity_mode),
                updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(topic.id)
        .bind(&meta.title)
        .bind(&meta.description)
        .bind(&meta.difficulty)
        .bind(&meta.learning_goal)
        .bind(&meta.icon_emoji)
        .bind(&meta.accent_color)
        .bind(&meta.activity_mode)
        .execute(&mut *tx)
        .await?;

        if let Some(ref new_tags) = meta.tags {
            sync_topic_tags_tx(&mut tx, topic.id, new_tags).await?;
        }
    }

    let mut next_unit_order: i32 = units.iter().map(|u| u.order_index).max().unwrap_or(0) + 1;
    let mut max_level_order_by_unit: HashMap<Uuid, i32> = HashMap::new();
    for lvl in &levels {
        let entry = max_level_order_by_unit.entry(lvl.unit_id).or_insert(0);
        if lvl.order_index > *entry {
            *entry = lvl.order_index;
        }
    }

    let mut added_unit_ids: HashSet<Uuid> = HashSet::new();

    for op in &proposal.unit_edits {
        match op.action.as_str() {
            "update" => {
                if let Some(uid) = op.unit_id {
                    let obj_val = op
                        .learning_objectives
                        .as_ref()
                        .map(|v| serde_json::to_value(v).unwrap_or_else(|_| json!([])));
                    sqlx::query(
                        r#"
                        UPDATE units
                        SET title = COALESCE($2, title),
                            description = COALESCE($3, description),
                            color_theme = COALESCE($4, color_theme),
                            learning_objectives = COALESCE($5, learning_objectives)
                        WHERE id = $1 AND topic_id = $6
                        "#,
                    )
                    .bind(uid)
                    .bind(&op.title)
                    .bind(&op.description)
                    .bind(&op.color_theme)
                    .bind(obj_val)
                    .bind(topic.id)
                    .execute(&mut *tx)
                    .await?;
                }
            }
            "add" => {
                let new_unit_id = Uuid::new_v4();
                added_unit_ids.insert(new_unit_id);
                let order_idx = next_unit_order;
                next_unit_order += 1;
                let title = op.title.clone().unwrap_or_else(|| format!("Unit {order_idx}"));
                let desc = op.description.clone().unwrap_or_default();
                let theme = op
                    .color_theme
                    .clone()
                    .unwrap_or_else(|| "blue".to_string());
                let obj_val = serde_json::to_value(
                    op.learning_objectives.as_deref().unwrap_or(&[]),
                )
                .unwrap_or_else(|_| json!([]));

                sqlx::query(
                    r#"
                    INSERT INTO units (
                        id, topic_id, order_index, title, description,
                        color_theme, learning_objectives, generation_status
                    )
                    VALUES ($1, $2, $3, $4, $5, $6, $7, 'ready')
                    "#,
                )
                .bind(new_unit_id)
                .bind(topic.id)
                .bind(order_idx)
                .bind(&title)
                .bind(&desc)
                .bind(&theme)
                .bind(obj_val)
                .execute(&mut *tx)
                .await?;

                for (l_idx, lvl) in op.levels.iter().enumerate() {
                    let level_id = Uuid::new_v4();
                    let content_val =
                        serde_json::to_value(&lvl.content_json).unwrap_or_else(|_| json!({}));
                    sqlx::query(
                        r#"
                        INSERT INTO levels (
                            id, unit_id, topic_id, order_index, title, subtitle,
                            level_type, xp_reward, needs_image, image_prompt,
                            image_status, content_json
                        )
                        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, false, NULL, 'none', $9)
                        "#,
                    )
                    .bind(level_id)
                    .bind(new_unit_id)
                    .bind(topic.id)
                    .bind((l_idx + 1) as i32)
                    .bind(lvl.title.trim())
                    .bind(lvl.subtitle.trim())
                    .bind(&lvl.level_type)
                    .bind(lvl.xp_reward)
                    .bind(content_val)
                    .execute(&mut *tx)
                    .await?;
                }
            }
            _ => {}
        }
    }

    for op in &proposal.level_edits {
        match op.action.as_str() {
            "update" => {
                if let Some(lid) = op.level_id {
                    let content_val = op
                        .content_json
                        .as_ref()
                        .map(|c| serde_json::to_value(c).unwrap_or_else(|_| json!({})));
                    sqlx::query(
                        r#"
                        UPDATE levels
                        SET title = COALESCE($2, title),
                            subtitle = COALESCE($3, subtitle),
                            level_type = COALESCE($4, level_type),
                            xp_reward = COALESCE($5, xp_reward),
                            content_json = COALESCE($6, content_json)
                        WHERE id = $1 AND topic_id = $7
                        "#,
                    )
                    .bind(lid)
                    .bind(&op.title)
                    .bind(&op.subtitle)
                    .bind(&op.level_type)
                    .bind(op.xp_reward)
                    .bind(content_val)
                    .bind(topic.id)
                    .execute(&mut *tx)
                    .await?;
                }
            }
            "add" => {
                if let (Some(uid), Some(ref content)) = (op.unit_id, &op.content_json) {
                    let next_lvl_order = {
                        let entry = max_level_order_by_unit.entry(uid).or_insert(0);
                        *entry += 1;
                        *entry
                    };
                    let level_id = Uuid::new_v4();
                    let content_val =
                        serde_json::to_value(content).unwrap_or_else(|_| json!({}));
                    sqlx::query(
                        r#"
                        INSERT INTO levels (
                            id, unit_id, topic_id, order_index, title, subtitle,
                            level_type, xp_reward, needs_image, image_prompt,
                            image_status, content_json
                        )
                        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, false, NULL, 'none', $9)
                        "#,
                    )
                    .bind(level_id)
                    .bind(uid)
                    .bind(topic.id)
                    .bind(next_lvl_order)
                    .bind(op.title.as_deref().unwrap_or("New Level"))
                    .bind(op.subtitle.as_deref().unwrap_or(""))
                    .bind(op.level_type.as_deref().unwrap_or("practice"))
                    .bind(op.xp_reward.unwrap_or(25))
                    .bind(content_val)
                    .execute(&mut *tx)
                    .await?;
                }
            }
            _ => {}
        }
    }

    sqlx::query("UPDATE topics SET updated_at = NOW() WHERE id = $1")
        .bind(topic.id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(ApplyTopicImprovementResponse {
        ok: true,
        summary: proposal.summary,
        applied_changes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn sample_topic() -> TopicRow {
        TopicRow {
            id: Uuid::new_v4(),
            account_id: Uuid::nil(),
            creator_id: Uuid::new_v4(),
            title: "Rust Basics".to_string(),
            prompt: "Teach Rust".to_string(),
            description: "Learn Rust fundamentals".to_string(),
            difficulty: "beginner".to_string(),
            icon_emoji: "🦀".to_string(),
            accent_color: "#10B981".to_string(),
            learning_goal: "Write safe Rust".to_string(),
            generation_status: "ready".to_string(),
            share_code: "abc".to_string(),
            share_link_enabled: false,
            is_public: false,
            visibility: "private".to_string(),
            published_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            activity_mode: "hybrid".to_string(),
            biome: "meadow".to_string(),
            age_band: "general".to_string(),
            source_type: "ai".to_string(),
            quality_score: None,
            quality_report: None,
        }
    }

    fn sample_unit(topic_id: Uuid) -> UnitRow {
        UnitRow {
            id: Uuid::new_v4(),
            topic_id,
            order_index: 1,
            title: "Ownership".to_string(),
            description: "Memory ownership".to_string(),
            color_theme: "green".to_string(),
            building_type: "hut".to_string(),
            learning_objectives: json!(["Understand moves"]),
            generation_status: "ready".to_string(),
            generation_stage: "ready".to_string(),
            generation_error: None,
            quality_score: None,
            quality_report: None,
            created_at: Utc::now(),
        }
    }

    fn sample_level(topic_id: Uuid, unit_id: Uuid) -> LevelRow {
        LevelRow {
            id: Uuid::new_v4(),
            unit_id,
            topic_id,
            order_index: 1,
            title: "Borrowing".to_string(),
            subtitle: "References".to_string(),
            level_type: "concept".to_string(),
            difficulty: "easy".to_string(),
            xp_reward: 25,
            needs_image: false,
            image_prompt: None,
            image_url: None,
            image_status: "none".to_string(),
            content_json: None,
            created_at: Utc::now(),
        }
    }

    #[test]
    fn validates_and_previews_topic_and_level_edits() {
        let topic = sample_topic();
        let unit = sample_unit(topic.id);
        let level = sample_level(topic.id, unit.id);

        let mut proposal = TopicEditProposal {
            summary: "Clarify title and add a new practice level".to_string(),
            rationale: "Owner asked for more practice".to_string(),
            topic_updates: Some(TopicMetadataPatch {
                title: Some("Rust Ownership Mastery".to_string()),
                description: None,
                difficulty: Some("intermediate".to_string()),
                learning_goal: None,
                icon_emoji: None,
                accent_color: None,
                activity_mode: None,
                tags: Some(vec!["Rust".to_string(), "Systems".to_string()]),
            }),
            unit_edits: vec![],
            level_edits: vec![LevelEditOp {
                action: "add".to_string(),
                level_id: None,
                unit_id: Some(unit.id),
                title: Some("Borrow Checker Practice".to_string()),
                subtitle: Some("Spot invalid borrows".to_string()),
                level_type: Some("practice".to_string()),
                xp_reward: Some(30),
                content_json: Some(LevelContentJson {
                    concept_cards: vec![ConceptCard {
                        id: String::new(),
                        title: "Shared vs Mutable".to_string(),
                        body: "You can have many &T or one &mut T.".to_string(),
                        key_takeaway: "No aliasing with mutability.".to_string(),
                        mnemonic: None,
                        example: None,
                        blocks: vec![],
                    }],
                    exercises: vec![Exercise::MultipleChoice {
                        id: String::new(),
                        prompt: "Which is allowed?".to_string(),
                        options: vec!["Two &T".to_string(), "Two &mut T".to_string()],
                        correct_index: 0,
                        explanation: "Shared refs are Copy.".to_string(),
                        misconception_note: String::new(),
                        hint: None,
                        media: None,
                    }],
                }),
            }],
        };

        let preview = validate_and_preview_proposal(
            &topic,
            &["rust".to_string()],
            &[unit],
            &[level],
            &mut proposal,
        )
        .expect("should validate");

        assert_eq!(preview.len(), 2);
        assert_eq!(preview[0].scope, "topic");
        assert_eq!(preview[1].scope, "level");
        assert_eq!(preview[1].action, "add");
    }

    #[test]
    fn rejects_empty_proposal_with_no_changes() {
        let topic = sample_topic();
        let mut proposal = TopicEditProposal {
            summary: "Nothing".to_string(),
            rationale: String::new(),
            topic_updates: Some(TopicMetadataPatch {
                title: Some(topic.title.clone()),
                description: None,
                difficulty: None,
                learning_goal: None,
                icon_emoji: None,
                accent_color: None,
                activity_mode: None,
                tags: None,
            }),
            unit_edits: vec![],
            level_edits: vec![],
        };

        let err = validate_and_preview_proposal(&topic, &[], &[], &[], &mut proposal)
            .expect_err("should reject no-op proposal");
        assert!(err.contains("No concrete changes"));
    }

    #[test]
    fn rejects_foreign_unit_id() {
        let topic = sample_topic();
        let mut proposal = TopicEditProposal {
            summary: "Update foreign unit".to_string(),
            rationale: String::new(),
            topic_updates: None,
            unit_edits: vec![UnitEditOp {
                action: "update".to_string(),
                unit_id: Some(Uuid::new_v4()),
                title: Some("Hacked".to_string()),
                description: None,
                color_theme: None,
                learning_objectives: None,
                levels: vec![],
            }],
            level_edits: vec![],
        };

        let err = validate_and_preview_proposal(&topic, &[], &[], &[], &mut proposal)
            .expect_err("should reject foreign unit");
        assert!(err.contains("does not belong to this topic"));
    }
}
