use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use rand::{distributions::Alphanumeric, Rng};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::{AuthUser, EducatorUser},
    models::{
        curriculum::{
            normalize_level_content, validate_concept_card, validate_exercise, ContentBlock,
            ConceptCard, Exercise, LevelContentJson, PortableTopicJson,
        },
        topic::{LevelRow, TopicRow, UnitRow},
    },
    services::{
        generator::sync_topic_tags_tx,
        island_layout::{
            default_building_for_unit, default_level_difficulty, ensure_user_island_initialized,
            normalize_biome, ALLOWED_BUILDING_TYPES,
        },
    },
    state::AppState,
};

fn generate_share_code() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(10)
        .map(char::from)
        .collect::<String>()
        .to_uppercase()
}

fn normalize_topic_difficulty(raw: Option<&str>) -> &'static str {
    match raw.map(str::trim).unwrap_or("beginner").to_ascii_lowercase().as_str() {
        "intermediate" => "intermediate",
        "advanced" => "advanced",
        _ => "beginner",
    }
}

fn normalize_level_type(raw: Option<&str>) -> &'static str {
    match raw.map(str::trim).unwrap_or("lesson").to_ascii_lowercase().as_str() {
        "practice" => "practice",
        "boss_review" | "boss" | "review" => "boss_review",
        _ => "lesson",
    }
}

fn normalize_level_difficulty(raw: Option<&str>) -> &'static str {
    match raw.map(str::trim).unwrap_or("easy").to_ascii_lowercase().as_str() {
        "medium" => "medium",
        "hard" => "hard",
        _ => "easy",
    }
}

fn normalize_building_type(raw: Option<&str>) -> String {
    let candidate = raw.map(|s| s.trim().to_ascii_lowercase()).unwrap_or_default();
    if ALLOWED_BUILDING_TYPES.contains(&candidate.as_str()) {
        candidate
    } else {
        "hut".to_string()
    }
}

async fn require_topic_owner(
    pool: &sqlx::PgPool,
    topic_id: Uuid,
    user_id: Uuid,
    is_admin: bool,
) -> Result<TopicRow, AppError> {
    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".into()))?;

    if topic.creator_id != user_id && !is_admin {
        return Err(AppError::Forbidden(
            "Only the topic owner can edit this topic".into(),
        ));
    }

    Ok(topic)
}

#[derive(Debug, Deserialize)]
pub struct CreateManualTopicRequest {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub difficulty: Option<String>,
    pub icon_emoji: Option<String>,
    pub accent_color: Option<String>,
    pub biome: Option<String>,
    pub learning_goal: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

pub async fn create_manual_topic(
    State(state): State<AppState>,
    EducatorUser(auth): EducatorUser,
    Json(req): Json<CreateManualTopicRequest>,
) -> Result<(StatusCode, Json<TopicRow>), AppError> {
    let title = req.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::BadRequest("Topic title is required".into()));
    }

    let description = if req.description.trim().is_empty() {
        format!("A custom interactive course on {title}.")
    } else {
        req.description.trim().to_string()
    };
    let difficulty = normalize_topic_difficulty(req.difficulty.as_deref());
    let icon_emoji = req
        .icon_emoji
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("🌱")
        .to_string();
    let accent_color = req
        .accent_color
        .as_deref()
        .map(str::trim)
        .filter(|s| s.starts_with('#') && (s.len() == 4 || s.len() == 7))
        .unwrap_or("#10B981")
        .to_string();
    let biome = normalize_biome(req.biome.as_deref());
    let learning_goal = req
        .learning_goal
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Master core concepts through hands-on practice")
        .to_string();

    let topic_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let level_id = Uuid::new_v4();
    let share_code = generate_share_code();

    let mut starter_content = LevelContentJson {
        concept_cards: vec![ConceptCard {
            id: "c1".to_string(),
            title: "Welcome to Your First Lesson".to_string(),
            body: "Edit this concept card or add text, code, images, audio, and video blocks."
                .to_string(),
            key_takeaway: "You can customize every block and exercise in the Visual Studio."
                .to_string(),
            mnemonic: None,
            example: None,
            blocks: vec![
                ContentBlock::Text {
                    id: "blk_1".to_string(),
                    content:
                        "Edit this concept card or add text, code, images, audio, and video blocks."
                            .to_string(),
                },
                ContentBlock::Callout {
                    id: "blk_2".to_string(),
                    variant: "takeaway".to_string(),
                    title: Some("Key Takeaway".to_string()),
                    content:
                        "You can customize every block and exercise in the Visual Studio."
                            .to_string(),
                },
            ],
        }],
        exercises: vec![Exercise::MultipleChoice {
            id: "ex1".to_string(),
            prompt: "Ready to customize this starter quiz?".to_string(),
            options: vec![
                "Yes, let's build!".to_string(),
                "I'll edit this question next".to_string(),
            ],
            correct_index: 0,
            explanation: "You can add Multiple Choice, Fill Blank, Match Pairs, Order Sequence, True/False, and Guided Activities.".to_string(),
            misconception_note: String::new(),
            hint: None,
            media: None,
        }],
    };
    normalize_level_content(&mut starter_content);

    let mut tx = state.pool.begin().await?;

    let topic: TopicRow = sqlx::query_as(
        r#"
        INSERT INTO topics (
            id, account_id, creator_id, title, prompt, description, difficulty,
            icon_emoji, accent_color, learning_goal, activity_mode, biome, source_type,
            generation_status, share_code, share_link_enabled, is_public, visibility
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'auto', $11, 'manual', 'ready', $12, FALSE, FALSE, 'private')
        RETURNING *
        "#,
    )
    .bind(topic_id)
    .bind(auth.account_id)
    .bind(auth.id)
    .bind(&title)
    .bind(&title)
    .bind(&description)
    .bind(difficulty)
    .bind(&icon_emoji)
    .bind(&accent_color)
    .bind(&learning_goal)
    .bind(&biome)
    .bind(&share_code)
    .fetch_one(&mut *tx)
    .await?;

    sync_topic_tags_tx(&mut tx, topic_id, &req.tags).await?;

    let building_type = default_building_for_unit(&biome, 1);
    sqlx::query(
        r#"
        INSERT INTO units (
            id, topic_id, order_index, title, description, color_theme, building_type,
            learning_objectives, generation_status
        )
        VALUES ($1, $2, 1, 'Unit 1: Foundations', 'Starter unit created in Visual Studio', 'green', $3, '[]'::jsonb, 'ready')
        "#,
    )
    .bind(unit_id)
    .bind(topic_id)
    .bind(building_type)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO levels (
            id, unit_id, topic_id, order_index, title, subtitle, level_type, difficulty,
            xp_reward, needs_image, image_status, content_json
        )
        VALUES ($1, $2, $3, 1, 'Lesson 1', 'Introduction', 'lesson', 'easy', 20, FALSE, 'none', $4)
        "#,
    )
    .bind(level_id)
    .bind(unit_id)
    .bind(topic_id)
    .bind(serde_json::to_value(&starter_content).unwrap_or_else(|_| json!({})))
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO topic_enrollments (id, user_id, topic_id, role) VALUES ($1, $2, $3, 'owner')",
    )
    .bind(Uuid::new_v4())
    .bind(auth.id)
    .bind(topic_id)
    .execute(&mut *tx)
    .await?;

    ensure_user_island_initialized(&mut tx, auth.id, topic_id, &biome).await?;
    tx.commit().await?;

    Ok((StatusCode::CREATED, Json(topic)))
}

pub async fn import_topic_json(
    State(state): State<AppState>,
    EducatorUser(auth): EducatorUser,
    Json(raw): Json<Value>,
) -> Result<(StatusCode, Json<TopicRow>), AppError> {
    let mut parsed: PortableTopicJson = serde_json::from_value(raw)
        .map_err(|e| AppError::BadRequest(format!("Invalid topic JSON format: {e}")))?;

    let title = parsed.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::BadRequest("Imported topic JSON must have a title".into()));
    }

    let biome = normalize_biome(Some(&parsed.biome));
    let difficulty = normalize_topic_difficulty(Some(&parsed.difficulty));
    let topic_id = Uuid::new_v4();
    let share_code = generate_share_code();

    let mut tx = state.pool.begin().await?;

    let topic: TopicRow = sqlx::query_as(
        r#"
        INSERT INTO topics (
            id, account_id, creator_id, title, prompt, description, difficulty,
            icon_emoji, accent_color, learning_goal, activity_mode, biome, source_type,
            generation_status, share_code, share_link_enabled, is_public, visibility
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'imported', 'ready', $13, FALSE, FALSE, 'private')
        RETURNING *
        "#,
    )
    .bind(topic_id)
    .bind(auth.account_id)
    .bind(auth.id)
    .bind(&title)
    .bind(&title)
    .bind(parsed.description.trim())
    .bind(difficulty)
    .bind(if parsed.icon_emoji.trim().is_empty() { "🌱" } else { parsed.icon_emoji.trim() })
    .bind(if parsed.accent_color.trim().is_empty() { "#10B981" } else { parsed.accent_color.trim() })
    .bind(parsed.learning_goal.trim())
    .bind(match parsed.activity_mode.trim() {
        "hands_on" => "hands_on",
        "quiz_only" => "quiz_only",
        _ => "auto",
    })
    .bind(&biome)
    .bind(&share_code)
    .fetch_one(&mut *tx)
    .await?;

    sync_topic_tags_tx(&mut tx, topic_id, &parsed.tags).await?;

    let themes = ["green", "blue", "purple", "gold", "coral"];
    if parsed.units.is_empty() {
        return Err(AppError::BadRequest(
            "Imported topic JSON must contain at least one unit".into(),
        ));
    }

    for (u_idx, unit) in parsed.units.iter_mut().enumerate() {
        let unit_id = Uuid::new_v4();
        let unit_order = if unit.order_index > 0 {
            unit.order_index
        } else {
            (u_idx + 1) as i32
        };
        let color_theme = if unit.color_theme.trim().is_empty() {
            themes[u_idx % themes.len()].to_string()
        } else {
            unit.color_theme.trim().to_string()
        };
        let building_type = if ALLOWED_BUILDING_TYPES.contains(&unit.building_type.trim()) {
            unit.building_type.trim().to_string()
        } else {
            default_building_for_unit(&biome, unit_order).to_string()
        };

        sqlx::query(
            r#"
            INSERT INTO units (
                id, topic_id, order_index, title, description, color_theme, building_type,
                learning_objectives, generation_status
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'ready')
            "#,
        )
        .bind(unit_id)
        .bind(topic_id)
        .bind(unit_order)
        .bind(unit.title.trim())
        .bind(unit.description.trim())
        .bind(&color_theme)
        .bind(&building_type)
        .bind(serde_json::to_value(&unit.learning_objectives).unwrap_or_else(|_| json!([])))
        .execute(&mut *tx)
        .await?;

        for (l_idx, lvl) in unit.levels.iter_mut().enumerate() {
            let level_id = Uuid::new_v4();
            let lvl_order = if lvl.order_index > 0 {
                lvl.order_index
            } else {
                (l_idx + 1) as i32
            };
            let lvl_type = normalize_level_type(Some(&lvl.level_type));
            let lvl_diff = if matches!(lvl.difficulty.trim(), "easy" | "medium" | "hard") {
                lvl.difficulty.trim().to_string()
            } else {
                default_level_difficulty(lvl_order, lvl_type).to_string()
            };

            let mut content = lvl.content_json.clone().unwrap_or_else(|| LevelContentJson {
                concept_cards: lvl.concept_cards.clone(),
                exercises: lvl.exercises.clone(),
            });
            normalize_level_content(&mut content);

            sqlx::query(
                r#"
                INSERT INTO levels (
                    id, unit_id, topic_id, order_index, title, subtitle,
                    level_type, difficulty, xp_reward, needs_image, image_url, image_status, content_json
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, FALSE, $10, $11, $12)
                "#,
            )
            .bind(level_id)
            .bind(unit_id)
            .bind(topic_id)
            .bind(lvl_order)
            .bind(lvl.title.trim())
            .bind(lvl.subtitle.trim())
            .bind(lvl_type)
            .bind(&lvl_diff)
            .bind(lvl.xp_reward.clamp(10, 100))
            .bind(&lvl.image_url)
            .bind(if lvl.image_url.is_some() { "ready" } else { "none" })
            .bind(serde_json::to_value(&content).unwrap_or_else(|_| json!({})))
            .execute(&mut *tx)
            .await?;
        }
    }

    sqlx::query(
        "INSERT INTO topic_enrollments (id, user_id, topic_id, role) VALUES ($1, $2, $3, 'owner')",
    )
    .bind(Uuid::new_v4())
    .bind(auth.id)
    .bind(topic_id)
    .execute(&mut *tx)
    .await?;

    ensure_user_island_initialized(&mut tx, auth.id, topic_id, &biome).await?;
    tx.commit().await?;

    Ok((StatusCode::CREATED, Json(topic)))
}

#[derive(Debug, Deserialize)]
pub struct UpdateTopicMetadataRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub difficulty: Option<String>,
    pub icon_emoji: Option<String>,
    pub accent_color: Option<String>,
    pub biome: Option<String>,
    pub learning_goal: Option<String>,
    pub tags: Option<Vec<String>>,
}

pub async fn update_topic_metadata(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
    Json(req): Json<UpdateTopicMetadataRequest>,
) -> Result<Json<TopicRow>, AppError> {
    let existing = require_topic_owner(&state.pool, topic_id, auth.id, auth.is_admin).await?;

    let title = req
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&existing.title)
        .to_string();
    let description = req
        .description
        .as_deref()
        .map(str::trim)
        .unwrap_or(&existing.description)
        .to_string();
    let difficulty = req
        .difficulty
        .as_deref()
        .map(|d| normalize_topic_difficulty(Some(d)).to_string())
        .unwrap_or(existing.difficulty);
    let icon_emoji = req
        .icon_emoji
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&existing.icon_emoji)
        .to_string();
    let accent_color = req
        .accent_color
        .as_deref()
        .map(str::trim)
        .filter(|s| s.starts_with('#'))
        .unwrap_or(&existing.accent_color)
        .to_string();
    let biome = req
        .biome
        .as_deref()
        .map(|b| normalize_biome(Some(b)))
        .unwrap_or(existing.biome);
    let learning_goal = req
        .learning_goal
        .as_deref()
        .map(str::trim)
        .unwrap_or(&existing.learning_goal)
        .to_string();

    let mut tx = state.pool.begin().await?;
    let updated: TopicRow = sqlx::query_as(
        r#"
        UPDATE topics
        SET title = $2, description = $3, difficulty = $4, icon_emoji = $5,
            accent_color = $6, biome = $7, learning_goal = $8, updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(topic_id)
    .bind(&title)
    .bind(&description)
    .bind(&difficulty)
    .bind(&icon_emoji)
    .bind(&accent_color)
    .bind(&biome)
    .bind(&learning_goal)
    .fetch_one(&mut *tx)
    .await?;

    if let Some(tags) = req.tags {
        sync_topic_tags_tx(&mut tx, topic_id, &tags).await?;
    }

    tx.commit().await?;
    Ok(Json(updated))
}

#[derive(Debug, Deserialize)]
pub struct CreateUnitRequest {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub color_theme: Option<String>,
    pub building_type: Option<String>,
    #[serde(default)]
    pub learning_objectives: Vec<String>,
}

pub async fn create_unit(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
    Json(req): Json<CreateUnitRequest>,
) -> Result<(StatusCode, Json<UnitRow>), AppError> {
    let topic = require_topic_owner(&state.pool, topic_id, auth.id, auth.is_admin).await?;
    let title = req.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::BadRequest("Unit title is required".into()));
    }

    let mut tx = state.pool.begin().await?;
    let max_order: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(order_index), 0) FROM units WHERE topic_id = $1",
    )
    .bind(topic_id)
    .fetch_one(&mut *tx)
    .await?;
    let next_order = max_order + 1;

    let color_theme = req
        .color_theme
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("green")
        .to_string();
    let building_type = req
        .building_type
        .as_deref()
        .map(|b| normalize_building_type(Some(b)))
        .unwrap_or_else(|| default_building_for_unit(&topic.biome, next_order).to_string());

    let unit: UnitRow = sqlx::query_as(
        r#"
        INSERT INTO units (
            id, topic_id, order_index, title, description, color_theme, building_type,
            learning_objectives, generation_status
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'ready')
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(topic_id)
    .bind(next_order)
    .bind(&title)
    .bind(req.description.trim())
    .bind(&color_theme)
    .bind(&building_type)
    .bind(serde_json::to_value(&req.learning_objectives).unwrap_or_else(|_| json!([])))
    .fetch_one(&mut *tx)
    .await?;

    ensure_user_island_initialized(&mut tx, auth.id, topic_id, &topic.biome).await?;
    tx.commit().await?;

    Ok((StatusCode::CREATED, Json(unit)))
}

#[derive(Debug, Deserialize)]
pub struct UpdateUnitRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub color_theme: Option<String>,
    pub building_type: Option<String>,
    pub learning_objectives: Option<Vec<String>>,
}

pub async fn update_unit(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, unit_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateUnitRequest>,
) -> Result<Json<UnitRow>, AppError> {
    require_topic_owner(&state.pool, topic_id, auth.id, auth.is_admin).await?;

    let existing: UnitRow =
        sqlx::query_as("SELECT * FROM units WHERE id = $1 AND topic_id = $2")
            .bind(unit_id)
            .bind(topic_id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| AppError::NotFound("Unit not found".into()))?;

    let title = req
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&existing.title)
        .to_string();
    let description = req
        .description
        .as_deref()
        .map(str::trim)
        .unwrap_or(&existing.description)
        .to_string();
    let color_theme = req
        .color_theme
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&existing.color_theme)
        .to_string();
    let building_type = req
        .building_type
        .as_deref()
        .map(|b| normalize_building_type(Some(b)))
        .unwrap_or(existing.building_type);
    let objectives = req
        .learning_objectives
        .map(|v| serde_json::to_value(v).unwrap_or_else(|_| json!([])))
        .unwrap_or(existing.learning_objectives);

    let updated: UnitRow = sqlx::query_as(
        r#"
        UPDATE units
        SET title = $3, description = $4, color_theme = $5, building_type = $6, learning_objectives = $7
        WHERE id = $1 AND topic_id = $2
        RETURNING *
        "#,
    )
    .bind(unit_id)
    .bind(topic_id)
    .bind(&title)
    .bind(&description)
    .bind(&color_theme)
    .bind(&building_type)
    .bind(objectives)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(updated))
}

pub async fn delete_unit(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, unit_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    require_topic_owner(&state.pool, topic_id, auth.id, auth.is_admin).await?;

    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM units WHERE topic_id = $1")
        .bind(topic_id)
        .fetch_one(&state.pool)
        .await?;
    if count.0 <= 1 {
        return Err(AppError::BadRequest(
            "A topic must have at least one unit".into(),
        ));
    }

    let mut tx = state.pool.begin().await?;
    let res = sqlx::query("DELETE FROM units WHERE id = $1 AND topic_id = $2")
        .bind(unit_id)
        .bind(topic_id)
        .execute(&mut *tx)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Unit not found".into()));
    }

    // Re-pack order_index 1..N cleanly
    let remaining: Vec<(Uuid,)> =
        sqlx::query_as("SELECT id FROM units WHERE topic_id = $1 ORDER BY order_index ASC")
            .bind(topic_id)
            .fetch_all(&mut *tx)
            .await?;
    for (idx, (uid,)) in remaining.iter().enumerate() {
        sqlx::query("UPDATE units SET order_index = $2 WHERE id = $1")
            .bind(uid)
            .bind((idx + 1) as i32)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct ReorderIdsRequest {
    pub ids: Vec<Uuid>,
}

pub async fn reorder_units(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
    Json(req): Json<ReorderIdsRequest>,
) -> Result<Json<Value>, AppError> {
    require_topic_owner(&state.pool, topic_id, auth.id, auth.is_admin).await?;
    let mut tx = state.pool.begin().await?;

    // Shift to negative indices first to avoid UNIQUE(topic_id, order_index) collisions
    sqlx::query("UPDATE units SET order_index = -order_index - 1000 WHERE topic_id = $1")
        .bind(topic_id)
        .execute(&mut *tx)
        .await?;

    for (idx, uid) in req.ids.iter().enumerate() {
        sqlx::query("UPDATE units SET order_index = $3 WHERE id = $1 AND topic_id = $2")
            .bind(uid)
            .bind(topic_id)
            .bind((idx + 1) as i32)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Debug, Deserialize)]
pub struct CreateLevelRequest {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    pub level_type: Option<String>,
    pub difficulty: Option<String>,
    pub xp_reward: Option<i32>,
    pub content_json: Option<LevelContentJson>,
}

pub async fn create_level(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, unit_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CreateLevelRequest>,
) -> Result<(StatusCode, Json<LevelRow>), AppError> {
    require_topic_owner(&state.pool, topic_id, auth.id, auth.is_admin).await?;

    let unit_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM units WHERE id = $1 AND topic_id = $2)",
    )
    .bind(unit_id)
    .bind(topic_id)
    .fetch_one(&state.pool)
    .await?;
    if !unit_exists {
        return Err(AppError::NotFound("Unit not found".into()));
    }

    let title = req.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::BadRequest("Level title is required".into()));
    }

    let max_order: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(order_index), 0) FROM levels WHERE unit_id = $1",
    )
    .bind(unit_id)
    .fetch_one(&state.pool)
    .await?;
    let next_order = max_order + 1;

    let lvl_type = normalize_level_type(req.level_type.as_deref());
    let lvl_diff = req
        .difficulty
        .as_deref()
        .map(|d| normalize_level_difficulty(Some(d)))
        .unwrap_or_else(|| default_level_difficulty(next_order, lvl_type));
    let xp_reward = req.xp_reward.unwrap_or(20).clamp(10, 100);

    let mut content = req.content_json.unwrap_or_else(|| LevelContentJson {
        concept_cards: vec![ConceptCard {
            id: "c1".to_string(),
            title: title.clone(),
            body: "Add lesson explanation, code, images, audio, or video blocks here."
                .to_string(),
            key_takeaway: "Key concept summary.".to_string(),
            mnemonic: None,
            example: None,
            blocks: vec![ContentBlock::Text {
                id: "blk_1".to_string(),
                content: "Add lesson explanation, code, images, audio, or video blocks here."
                    .to_string(),
            }],
        }],
        exercises: vec![],
    });
    normalize_level_content(&mut content);

    let row: LevelRow = sqlx::query_as(
        r#"
        INSERT INTO levels (
            id, unit_id, topic_id, order_index, title, subtitle,
            level_type, difficulty, xp_reward, needs_image, image_status, content_json
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, FALSE, 'none', $10)
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(unit_id)
    .bind(topic_id)
    .bind(next_order)
    .bind(&title)
    .bind(req.subtitle.trim())
    .bind(lvl_type)
    .bind(lvl_diff)
    .bind(xp_reward)
    .bind(serde_json::to_value(&content).unwrap_or_else(|_| json!({})))
    .fetch_one(&state.pool)
    .await?;

    sqlx::query("UPDATE units SET generation_status = 'ready' WHERE id = $1")
        .bind(unit_id)
        .execute(&state.pool)
        .await?;

    Ok((StatusCode::CREATED, Json(row)))
}

#[derive(Debug, Deserialize)]
pub struct UpdateLevelRequest {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    pub level_type: Option<String>,
    pub difficulty: Option<String>,
    pub xp_reward: Option<i32>,
    pub content_json: LevelContentJson,
}

pub async fn update_level(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, level_id)): Path<(Uuid, Uuid)>,
    Json(mut req): Json<UpdateLevelRequest>,
) -> Result<Json<LevelRow>, AppError> {
    require_topic_owner(&state.pool, topic_id, auth.id, auth.is_admin).await?;

    let existing: LevelRow =
        sqlx::query_as("SELECT * FROM levels WHERE id = $1 AND topic_id = $2")
            .bind(level_id)
            .bind(topic_id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| AppError::NotFound("Level not found".into()))?;

    let title = req.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::BadRequest("Level title cannot be empty".into()));
    }

    normalize_level_content(&mut req.content_json);
    for (idx, card) in req.content_json.concept_cards.iter().enumerate() {
        validate_concept_card(card)
            .map_err(|e| AppError::BadRequest(format!("Concept card {}: {e}", idx + 1)))?;
    }
    for (idx, ex) in req.content_json.exercises.iter().enumerate() {
        validate_exercise(ex)
            .map_err(|e| AppError::BadRequest(format!("Exercise {}: {e}", idx + 1)))?;
    }

    let lvl_type = req
        .level_type
        .as_deref()
        .map(|t| normalize_level_type(Some(t)).to_string())
        .unwrap_or(existing.level_type);
    let lvl_diff = req
        .difficulty
        .as_deref()
        .map(|d| normalize_level_difficulty(Some(d)).to_string())
        .unwrap_or(existing.difficulty);
    let xp_reward = req.xp_reward.unwrap_or(existing.xp_reward).clamp(10, 100);

    let updated: LevelRow = sqlx::query_as(
        r#"
        UPDATE levels
        SET title = $3, subtitle = $4, level_type = $5, difficulty = $6,
            xp_reward = $7, content_json = $8
        WHERE id = $1 AND topic_id = $2
        RETURNING *
        "#,
    )
    .bind(level_id)
    .bind(topic_id)
    .bind(&title)
    .bind(req.subtitle.trim())
    .bind(&lvl_type)
    .bind(&lvl_diff)
    .bind(xp_reward)
    .bind(serde_json::to_value(&req.content_json).unwrap_or_else(|_| json!({})))
    .fetch_one(&state.pool)
    .await?;

    sqlx::query("UPDATE topics SET updated_at = NOW() WHERE id = $1")
        .bind(topic_id)
        .execute(&state.pool)
        .await?;

    Ok(Json(updated))
}

pub async fn delete_level(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, level_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    require_topic_owner(&state.pool, topic_id, auth.id, auth.is_admin).await?;

    let level: LevelRow =
        sqlx::query_as("SELECT * FROM levels WHERE id = $1 AND topic_id = $2")
            .bind(level_id)
            .bind(topic_id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| AppError::NotFound("Level not found".into()))?;

    let mut tx = state.pool.begin().await?;
    sqlx::query("DELETE FROM levels WHERE id = $1")
        .bind(level_id)
        .execute(&mut *tx)
        .await?;

    let remaining: Vec<(Uuid,)> =
        sqlx::query_as("SELECT id FROM levels WHERE unit_id = $1 ORDER BY order_index ASC")
            .bind(level.unit_id)
            .fetch_all(&mut *tx)
            .await?;
    for (idx, (lid,)) in remaining.iter().enumerate() {
        sqlx::query("UPDATE levels SET order_index = $2 WHERE id = $1")
            .bind(lid)
            .bind((idx + 1) as i32)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn reorder_levels(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, unit_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<ReorderIdsRequest>,
) -> Result<Json<Value>, AppError> {
    require_topic_owner(&state.pool, topic_id, auth.id, auth.is_admin).await?;
    let mut tx = state.pool.begin().await?;

    sqlx::query("UPDATE levels SET order_index = -order_index - 1000 WHERE unit_id = $1 AND topic_id = $2")
        .bind(unit_id)
        .bind(topic_id)
        .execute(&mut *tx)
        .await?;

    for (idx, lid) in req.ids.iter().enumerate() {
        sqlx::query("UPDATE levels SET order_index = $4 WHERE id = $1 AND unit_id = $2 AND topic_id = $3")
            .bind(lid)
            .bind(unit_id)
            .bind(topic_id)
            .bind((idx + 1) as i32)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}
