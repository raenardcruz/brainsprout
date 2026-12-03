use std::collections::HashMap;
use std::path::PathBuf;

use axum::{
    body::Body,
    extract::{Multipart, Path, Query, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use chrono::{Duration, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::{AdminUser, AuthUser},
    models::{
        curriculum::{Exercise, LevelContentJson},
        island::{
            AddIslandDecorRequest, ArchipelagoStateResponse, ArchipelagoUserSummary,
            BuiltInBlueprintDto, ClearFogWithShieldResponse, CreateIslandStructureRequest,
            CreateIslandStructureResponse, Custom3dModelDto, Custom3dModelRow, IslandDecorDto,
            IslandLevelSummaryDto, IslandStructureDto, IslandTopicDto, IslandUnitDto,
            PublicReviewQuestionDto, QuestionResultDto, ReviewQuery, StructureCatalogResponse,
            SubmitUnitReviewRequest, SubmitUnitReviewResponse, UnitReviewQuestionRow,
            UnitReviewSetResponse, UpdateCustom3dModelRequest, UpdateIslandDecorRequest,
            UpdatePositionRequest, UpgradeUnitResponse, UserIslandStructureRow,
            UserUnitIslandStateRow,
        },
        topic::{LevelRow, TopicRow, UnitRow},
        user::UserRow,
    },
    services::{
        ai_rate_limit::AiActionKind,
        fog::{
            compute_fog, evaluate_review, level_reward_for_difficulty,
            upgrade_cost_for_next_level,
        },
        gemini::{generate_json_with_documents, resolve_runtime_ai_config},
        island_layout::{
            ensure_user_island_initialized, pick_open_island_spot, ALLOWED_DECOR_ASSETS,
        },
        storage::{delete_stored_image_best_effort, resolve_stored_image_url, save_stored_asset},
    },
    state::AppState,
};

const MAX_MODEL_BYTES: usize = 20 * 1024 * 1024;

pub fn built_in_blueprints() -> Vec<BuiltInBlueprintDto> {
    vec![
        BuiltInBlueprintDto {
            building_type: "lantern_arch".into(),
            name: "Lantern Archway".into(),
            description: "Warm timber archway with twin hanging coastal lanterns.".into(),
            wood_cost: 15,
            stone_cost: 0,
        },
        BuiltInBlueprintDto {
            building_type: "gazebo".into(),
            name: "Garden Gazebo".into(),
            description: "Octagonal lakeside pavilion for quiet reflection and island charm.".into(),
            wood_cost: 20,
            stone_cost: 5,
        },
        BuiltInBlueprintDto {
            building_type: "hut".into(),
            name: "Cozy Study Hut".into(),
            description: "Compact timber cabin ideal for outposts and study nooks.".into(),
            wood_cost: 20,
            stone_cost: 10,
        },
        BuiltInBlueprintDto {
            building_type: "fountain".into(),
            name: "Stone Fountain".into(),
            description: "Carved limestone fountain with shimmering turquoise water.".into(),
            wood_cost: 10,
            stone_cost: 20,
        },
        BuiltInBlueprintDto {
            building_type: "workshop".into(),
            name: "Craft Workshop".into(),
            description: "Wide timber-framed hall for hands-on craftsmanship.".into(),
            wood_cost: 25,
            stone_cost: 15,
        },
        BuiltInBlueprintDto {
            building_type: "villa".into(),
            name: "Sunlit Villa".into(),
            description: "Airy coastal villa suited for scenic terraces and rest stops.".into(),
            wood_cost: 30,
            stone_cost: 15,
        },
        BuiltInBlueprintDto {
            building_type: "library".into(),
            name: "Knowledge Library".into(),
            description: "Warm gabled archive with glowing windows for your island square.".into(),
            wood_cost: 30,
            stone_cost: 20,
        },
        BuiltInBlueprintDto {
            building_type: "mill".into(),
            name: "Spinning Windmill".into(),
            description: "Animated rotor mill representing steady compounding progress.".into(),
            wood_cost: 35,
            stone_cost: 25,
        },
        BuiltInBlueprintDto {
            building_type: "watchtower".into(),
            name: "Harbor Watchtower".into(),
            description: "Tall timber-and-stone lookout overlooking the surrounding sea.".into(),
            wood_cost: 40,
            stone_cost: 30,
        },
        BuiltInBlueprintDto {
            building_type: "lighthouse".into(),
            name: "Beacon Lighthouse".into(),
            description: "Tall striped coastal tower with a glowing lantern crest.".into(),
            wood_cost: 45,
            stone_cost: 35,
        },
        BuiltInBlueprintDto {
            building_type: "citadel".into(),
            name: "Grand Citadel".into(),
            description: "Fortified stone-and-timber keep crowning a mastered island.".into(),
            wood_cost: 55,
            stone_cost: 45,
        },
        BuiltInBlueprintDto {
            building_type: "observatory".into(),
            name: "Brass Observatory".into(),
            description: "Domed astronomical rotunda with a brass-mounted sky telescope.".into(),
            wood_cost: 35,
            stone_cost: 30,
        },
        BuiltInBlueprintDto {
            building_type: "greenhouse".into(),
            name: "Sunlit Greenhouse".into(),
            description: "Glass-roofed conservatory brimming with coastal blooms.".into(),
            wood_cost: 25,
            stone_cost: 15,
        },
        BuiltInBlueprintDto {
            building_type: "pagoda".into(),
            name: "Lantern Pagoda".into(),
            description: "Two-tiered curved pavilion hung with warm glowing coastal lanterns.".into(),
            wood_cost: 35,
            stone_cost: 20,
        },
        BuiltInBlueprintDto {
            building_type: "clocktower".into(),
            name: "Town Clocktower".into(),
            description: "Timber-framed belfry tower with a glowing golden clock face.".into(),
            wood_cost: 35,
            stone_cost: 25,
        },
        BuiltInBlueprintDto {
            building_type: "atelier".into(),
            name: "Skylight Atelier".into(),
            description: "Cozy craft & art studio bathed in light from its angled skylight.".into(),
            wood_cost: 25,
            stone_cost: 10,
        },
    ]
}

pub fn built_in_cost(building_type: &str) -> (i32, i32) {
    built_in_blueprints()
        .into_iter()
        .find(|b| b.building_type == building_type)
        .map(|b| (b.wood_cost, b.stone_cost))
        .unwrap_or((20, 10))
}

async fn get_r2_base(state: &AppState) -> Option<String> {
    sqlx::query_scalar::<_, Option<String>>("SELECT r2_public_base_url FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await
        .ok()
        .flatten()
}

pub async fn get_archipelago_state(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<ArchipelagoStateResponse>, AppError> {
    let user: UserRow = sqlx::query_as("SELECT * FROM users WHERE id = $1")
        .bind(auth.id)
        .fetch_one(&state.pool)
        .await?;

    #[derive(sqlx::FromRow)]
    struct EnrollmentTopicRow {
        topic_id: Uuid,
        role: String,
        title: String,
        description: String,
        difficulty: String,
        icon_emoji: String,
        accent_color: String,
        biome: String,
        is_public: bool,
        tags: Vec<String>,
        island_wood: i32,
        island_stone: i32,
        island_shields: i32,
        fog_shield_until: Option<chrono::DateTime<Utc>>,
        island_pos_x: Option<f32>,
        island_pos_z: Option<f32>,
        island_sort_order: i32,
        decor_initialized: bool,
    }

    // Lazily initialize island positions/units/decor for any enrolled topic that lacks them
    let pending_init: Vec<(Uuid, String)> = sqlx::query_as(
        r#"
        SELECT t.id, t.biome
        FROM topic_enrollments e
        JOIN topics t ON t.id = e.topic_id
        WHERE e.user_id = $1
          AND (
              e.island_pos_x IS NULL
              OR e.island_pos_z IS NULL
              OR e.decor_initialized = FALSE
              OR EXISTS (
                  SELECT 1 FROM units u
                  WHERE u.topic_id = t.id
                    AND NOT EXISTS (
                        SELECT 1 FROM user_unit_island_state s
                        WHERE s.unit_id = u.id AND s.user_id = $1
                    )
              )
          )
        "#,
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;

    if !pending_init.is_empty() {
        let mut tx = state.pool.begin().await?;
        for (tid, biome) in pending_init {
            ensure_user_island_initialized(&mut tx, auth.id, tid, &biome).await?;
        }
        tx.commit().await?;
    }

    let enrollments: Vec<EnrollmentTopicRow> = sqlx::query_as(
        r#"
        SELECT
            t.id AS topic_id,
            e.role,
            t.title,
            t.description,
            t.difficulty,
            t.icon_emoji,
            t.accent_color,
            t.biome,
            t.is_public,
            ARRAY(
                SELECT tg.name
                FROM topic_tags tt
                JOIN tags tg ON tg.id = tt.tag_id
                WHERE tt.topic_id = t.id
                ORDER BY tg.name ASC
            ) AS tags,
            e.island_wood,
            e.island_stone,
            e.island_shields,
            e.fog_shield_until,
            e.island_pos_x,
            e.island_pos_z,
            e.island_sort_order,
            e.decor_initialized
        FROM topic_enrollments e
        JOIN topics t ON t.id = e.topic_id
        WHERE e.user_id = $1
        ORDER BY e.island_sort_order ASC, t.created_at ASC
        "#,
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;

    let all_units: Vec<UnitRow> = sqlx::query_as(
        r#"
        SELECT u.*
        FROM units u
        JOIN topic_enrollments e ON e.topic_id = u.topic_id
        WHERE e.user_id = $1
        ORDER BY u.topic_id, u.order_index ASC
        "#,
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;

    let all_levels: Vec<LevelRow> = sqlx::query_as(
        r#"
        SELECT l.*
        FROM levels l
        JOIN topic_enrollments e ON e.topic_id = l.topic_id
        WHERE e.user_id = $1
        ORDER BY l.unit_id, l.order_index ASC
        "#,
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;

    #[derive(sqlx::FromRow)]
    struct ProgRow {
        level_id: Uuid,
        completed: bool,
        best_score: i32,
        best_accuracy: f32,
        stars: i32,
        attempts: i32,
        island_reward_claimed: bool,
    }

    let prog_rows: Vec<ProgRow> = sqlx::query_as(
        "SELECT level_id, completed, best_score, best_accuracy, stars, attempts, island_reward_claimed
         FROM user_level_progress WHERE user_id = $1",
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;
    let prog_map: HashMap<Uuid, ProgRow> = prog_rows.into_iter().map(|p| (p.level_id, p)).collect();

    let unit_states: Vec<UserUnitIslandStateRow> = sqlx::query_as(
        "SELECT * FROM user_unit_island_state WHERE user_id = $1",
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;
    let unit_state_map: HashMap<Uuid, UserUnitIslandStateRow> =
        unit_states.into_iter().map(|s| (s.unit_id, s)).collect();

    let due_mistakes_by_unit: Vec<(Uuid, i64)> = sqlx::query_as(
        r#"
        SELECT l.unit_id, COUNT(*)
        FROM user_mistake_reviews m
        JOIN levels l ON l.id = m.level_id
        WHERE m.user_id = $1 AND m.next_review_at <= NOW()
        GROUP BY l.unit_id
        "#,
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;
    let unit_mistake_map: HashMap<Uuid, i64> = due_mistakes_by_unit.into_iter().collect();

    let all_structures: Vec<UserIslandStructureRow> = sqlx::query_as(
        "SELECT * FROM user_island_structures WHERE user_id = $1 ORDER BY created_at ASC",
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;

    let all_models: Vec<Custom3dModelRow> =
        sqlx::query_as("SELECT * FROM custom_3d_models")
            .fetch_all(&state.pool)
            .await?;
    let model_map: HashMap<Uuid, Custom3dModelRow> =
        all_models.into_iter().map(|m| (m.id, m)).collect();

    let all_decor: Vec<IslandDecorDto> = sqlx::query_as(
        "SELECT id, topic_id, asset_type, position_x, position_y, position_z, rotation_y, scale
         FROM user_island_decor WHERE user_id = $1 ORDER BY created_at ASC",
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;

    let r2_base = get_r2_base(&state).await;
    let now = Utc::now();
    let mut islands = Vec::with_capacity(enrollments.len());

    for enr in enrollments {
        let _ = enr.decor_initialized;
        let topic_units: Vec<&UnitRow> = all_units
            .iter()
            .filter(|u| u.topic_id == enr.topic_id)
            .collect();

        let mut prev_level_completed = true;
        let mut unit_dtos = Vec::with_capacity(topic_units.len());
        let mut total_levels_count = 0usize;
        let mut completed_levels_count = 0usize;
        let mut completed_units_count = 0usize;
        let mut due_reviews_count = 0usize;
        let mut topic_due_mistakes = 0i64;

        for (u_idx, unit) in topic_units.iter().enumerate() {
            let unit_ready = unit.generation_status == "ready";
            let unit_levels: Vec<&LevelRow> = all_levels
                .iter()
                .filter(|l| l.unit_id == unit.id)
                .collect();

            let mut level_dtos = Vec::with_capacity(unit_levels.len());
            let mut unit_completed_levels = 0usize;

            for lvl in &unit_levels {
                total_levels_count += 1;
                let prog = prog_map.get(&lvl.id);
                let completed = prog.map(|p| p.completed).unwrap_or(false);
                if completed {
                    unit_completed_levels += 1;
                    completed_levels_count += 1;
                }
                let unlocked = unit_ready && lvl.content_json.is_some() && (completed || prev_level_completed);
                prev_level_completed = completed;

                let (reward_type, reward_amount, _, _, _) =
                    level_reward_for_difficulty(&lvl.difficulty);

                level_dtos.push(IslandLevelSummaryDto {
                    id: lvl.id,
                    unit_id: lvl.unit_id,
                    order_index: lvl.order_index,
                    title: lvl.title.clone(),
                    subtitle: lvl.subtitle.clone(),
                    level_type: lvl.level_type.clone(),
                    difficulty: lvl.difficulty.clone(),
                    xp_reward: lvl.xp_reward,
                    reward_type: reward_type.to_string(),
                    reward_amount,
                    completed,
                    best_score: prog.map(|p| p.best_score).unwrap_or(0),
                    best_accuracy: prog.map(|p| p.best_accuracy).unwrap_or(0.0),
                    stars: prog.map(|p| p.stars).unwrap_or(0),
                    attempts: prog.map(|p| p.attempts).unwrap_or(0),
                    island_reward_claimed: prog.map(|p| p.island_reward_claimed).unwrap_or(false),
                    unlocked,
                });
            }

            let levels_total = unit_levels.len();
            let all_done = levels_total > 0 && unit_completed_levels >= levels_total;
            let any_unlocked = level_dtos.iter().any(|l| l.unlocked);
            let unit_status = if all_done {
                completed_units_count += 1;
                "built".to_string()
            } else if u_idx == 0 || any_unlocked {
                "ready".to_string()
            } else {
                "locked".to_string()
            };

            let u_state = unit_state_map.get(&unit.id);
            let pos_x = u_state.map(|s| s.position_x).unwrap_or(0.0);
            let pos_y = u_state.map(|s| s.position_y).unwrap_or(0.31);
            let pos_z = u_state.map(|s| s.position_z).unwrap_or(0.0);
            let upgrade_level = u_state.map(|s| s.upgrade_level).unwrap_or(0);
            let mastery_level = u_state.map(|s| s.mastery_level).unwrap_or(0);
            let last_reviewed_at = u_state.and_then(|s| s.last_reviewed_at);
            let next_review_at = u_state.and_then(|s| s.next_review_at);

            let fog = compute_fog(&unit_status, next_review_at, enr.fog_shield_until, now);
            if fog.is_foggy {
                due_reviews_count += 1;
            }

            let unit_mistakes = unit_mistake_map.get(&unit.id).copied().unwrap_or(0);
            topic_due_mistakes += unit_mistakes;

            unit_dtos.push(IslandUnitDto {
                id: unit.id,
                topic_id: unit.topic_id,
                order_index: unit.order_index,
                title: unit.title.clone(),
                description: unit.description.clone(),
                color_theme: unit.color_theme.clone(),
                building_type: unit.building_type.clone(),
                status: unit_status,
                generation_status: unit.generation_status.clone(),
                position_x: pos_x,
                position_y: pos_y,
                position_z: pos_z,
                upgrade_level,
                mastery_level,
                last_reviewed_at,
                next_review_at,
                is_foggy: fog.is_foggy,
                fog_intensity: fog.fog_intensity,
                overdue_hours: fog.overdue_hours,
                due_mistakes_count: unit_mistakes,
                levels_total,
                levels_completed: unit_completed_levels,
                levels: level_dtos,
            });
        }

        let total_units = unit_dtos.len();
        let progress_percent = if total_levels_count > 0 {
            ((completed_levels_count as f32 / total_levels_count as f32) * 100.0).round() as i32
        } else {
            0
        };

        let structures: Vec<IslandStructureDto> = all_structures
            .iter()
            .filter(|s| s.topic_id == enr.topic_id)
            .map(|s| {
                let model = s.custom_model_id.and_then(|mid| model_map.get(&mid));
                IslandStructureDto {
                    id: s.id,
                    topic_id: s.topic_id,
                    title: s.title.clone(),
                    summary_content: s.summary_content.clone(),
                    building_type: s.building_type.clone(),
                    custom_model_id: s.custom_model_id,
                    custom_model_url: model
                        .map(|m| resolve_stored_image_url(&m.storage_ref, r2_base.as_deref())),
                    custom_model_scale: model.map(|m| m.scale),
                    custom_model_y_offset: model.map(|m| m.y_offset),
                    position_x: s.position_x,
                    position_y: s.position_y,
                    position_z: s.position_z,
                    wood_cost: s.wood_cost,
                    stone_cost: s.stone_cost,
                }
            })
            .collect();

        let decor: Vec<IslandDecorDto> = all_decor
            .iter()
            .filter(|d| d.topic_id == enr.topic_id)
            .cloned()
            .collect();

        islands.push(IslandTopicDto {
            id: enr.topic_id,
            role: enr.role,
            title: enr.title,
            description: enr.description,
            difficulty: enr.difficulty,
            icon_emoji: enr.icon_emoji,
            accent_color: enr.accent_color,
            biome: enr.biome,
            is_public: enr.is_public,
            tags: enr.tags,
            island_wood: enr.island_wood,
            island_stone: enr.island_stone,
            island_shields: enr.island_shields,
            fog_shield_until: enr.fog_shield_until,
            position_x: enr.island_pos_x.unwrap_or(0.0),
            position_z: enr.island_pos_z.unwrap_or(0.0),
            sort_order: enr.island_sort_order,
            progress_percent,
            total_units,
            completed_units: completed_units_count,
            total_levels: total_levels_count,
            completed_levels: completed_levels_count,
            due_reviews_count,
            due_mistakes_count: topic_due_mistakes,
            units: unit_dtos,
            structures,
            decor,
        });
    }

    Ok(Json(ArchipelagoStateResponse {
        server_time: now,
        user: ArchipelagoUserSummary {
            id: user.id,
            username: user.username,
            display_name: user.display_name,
            is_admin: user.is_admin,
            ai_approved: user.is_admin || user.ai_approved,
            total_xp: user.total_xp,
            current_streak: user.current_streak,
            review_streak: user.review_streak,
            hearts: user.hearts,
        },
        islands,
    }))
}

pub async fn upgrade_unit_building(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, unit_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<UpgradeUnitResponse>, AppError> {
    let mut tx = state.pool.begin().await?;

    let (wood, stone): (i32, i32) = sqlx::query_as(
        "SELECT island_wood, island_stone FROM topic_enrollments
         WHERE user_id = $1 AND topic_id = $2 FOR UPDATE",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::Forbidden("Not enrolled in this topic".to_string()))?;

    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    ensure_user_island_initialized(&mut tx, auth.id, topic_id, &topic.biome).await?;

    let unit_state: UserUnitIslandStateRow = sqlx::query_as(
        "SELECT * FROM user_unit_island_state
         WHERE user_id = $1 AND topic_id = $2 AND unit_id = $3 FOR UPDATE",
    )
    .bind(auth.id)
    .bind(topic_id)
    .bind(unit_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Unit island state not found".to_string()))?;

    let (wood_cost, stone_cost) = upgrade_cost_for_next_level(unit_state.upgrade_level)
        .ok_or_else(|| AppError::BadRequest("Already at maximum upgrade level (Level 3)".into()))?;

    if wood < wood_cost || stone < stone_cost {
        return Err(AppError::BadRequest(format!(
            "Not enough materials on {}! Need {} Wood and {} Stone (you have {} Wood, {} Stone).",
            topic.title, wood_cost, stone_cost, wood, stone
        )));
    }

    let (island_wood, island_stone): (i32, i32) = sqlx::query_as(
        "UPDATE topic_enrollments
         SET island_wood = island_wood - $3,
             island_stone = island_stone - $4
         WHERE user_id = $1 AND topic_id = $2
         RETURNING island_wood, island_stone",
    )
    .bind(auth.id)
    .bind(topic_id)
    .bind(wood_cost)
    .bind(stone_cost)
    .fetch_one(&mut *tx)
    .await?;

    let new_level: i32 = sqlx::query_scalar(
        "UPDATE user_unit_island_state
         SET upgrade_level = upgrade_level + 1, updated_at = NOW()
         WHERE id = $1
         RETURNING upgrade_level",
    )
    .bind(unit_state.id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(UpgradeUnitResponse {
        unit_id,
        topic_id,
        upgrade_level: new_level,
        wood_spent: wood_cost,
        stone_spent: stone_cost,
        island_wood,
        island_stone,
    }))
}

pub async fn update_unit_position(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, unit_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdatePositionRequest>,
) -> Result<Json<Value>, AppError> {
    if !payload.position_x.is_finite()
        || !payload.position_y.is_finite()
        || !payload.position_z.is_finite()
    {
        return Err(AppError::BadRequest("Position coordinates must be finite".into()));
    }

    let pos_x = payload.position_x.clamp(-7.6, 7.6);
    let pos_y = payload.position_y.clamp(0.0, 2.5);
    let pos_z = payload.position_z.clamp(-6.8, 6.8);

    let res = sqlx::query(
        "UPDATE user_unit_island_state
         SET position_x = $4, position_y = $5, position_z = $6, updated_at = NOW()
         WHERE user_id = $1 AND topic_id = $2 AND unit_id = $3",
    )
    .bind(auth.id)
    .bind(topic_id)
    .bind(unit_id)
    .bind(pos_x)
    .bind(pos_y)
    .bind(pos_z)
    .execute(&state.pool)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Unit building not found".into()));
    }

    Ok(Json(json!({
        "unit_id": unit_id,
        "position_x": pos_x,
        "position_y": pos_y,
        "position_z": pos_z
    })))
}

async fn ensure_unit_review_questions(
    state: &AppState,
    unit: &UnitRow,
) -> Result<Vec<UnitReviewQuestionRow>, AppError> {
    let existing: Vec<UnitReviewQuestionRow> = sqlx::query_as(
        "SELECT * FROM unit_review_questions
         WHERE unit_id = $1
         ORDER BY is_ai_generated ASC, created_at ASC
         LIMIT 3",
    )
    .bind(unit.id)
    .fetch_all(&state.pool)
    .await?;

    if !existing.is_empty() {
        return Ok(existing);
    }

    // Extract multiple choice / true-false questions directly from this unit's levels
    let levels: Vec<LevelRow> =
        sqlx::query_as("SELECT * FROM levels WHERE unit_id = $1 ORDER BY order_index ASC")
            .bind(unit.id)
            .fetch_all(&state.pool)
            .await?;

    let mut extracted = Vec::new();
    for lvl in &levels {
        if let Some(ref val) = lvl.content_json {
            if let Ok(content) = serde_json::from_value::<LevelContentJson>(val.clone()) {
                for ex in content.exercises {
                    match ex {
                        Exercise::MultipleChoice {
                            prompt,
                            options,
                            correct_index,
                            explanation,
                            ..
                        } if options.len() >= 2 => {
                            extracted.push((prompt, options, correct_index as i32, explanation));
                        }
                        Exercise::TrueFalseSpot {
                            prompt,
                            statement,
                            is_true,
                            explanation,
                            ..
                        } => {
                            extracted.push((
                                format!("{prompt}: \"{statement}\""),
                                vec!["True".to_string(), "False".to_string()],
                                if is_true { 0 } else { 1 },
                                explanation,
                            ));
                        }
                        _ => {}
                    }
                    if extracted.len() >= 3 {
                        break;
                    }
                }
            }
        }
        if extracted.len() >= 3 {
            break;
        }
    }

    let mut out = Vec::new();
    for (prompt, options, correct_option, explanation) in extracted {
        let qid = Uuid::new_v4();
        let row: UnitReviewQuestionRow = sqlx::query_as(
            "INSERT INTO unit_review_questions (
                id, unit_id, prompt, options, correct_option, explanation, is_ai_generated
             )
             VALUES ($1, $2, $3, $4, $5, $6, FALSE)
             RETURNING *",
        )
        .bind(qid)
        .bind(unit.id)
        .bind(&prompt)
        .bind(serde_json::to_value(&options).unwrap_or_else(|_| json!([])))
        .bind(correct_option)
        .bind(&explanation)
        .fetch_one(&state.pool)
        .await?;
        out.push(row);
    }

    Ok(out)
}

#[derive(Deserialize)]
struct GeneratedReviewSet {
    questions: Vec<GeneratedReviewItem>,
}

#[derive(Deserialize)]
struct GeneratedReviewItem {
    prompt: String,
    options: Vec<String>,
    correct_option: i32,
    explanation: String,
}

pub async fn get_unit_review(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, unit_id)): Path<(Uuid, Uuid)>,
    Query(query): Query<ReviewQuery>,
) -> Result<Json<UnitReviewSetResponse>, AppError> {
    let enrolled: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM topic_enrollments WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_optional(&state.pool)
    .await?;
    if enrolled.is_none() {
        return Err(AppError::Forbidden("Not enrolled in this topic".into()));
    }

    let unit: UnitRow = sqlx::query_as("SELECT * FROM units WHERE id = $1 AND topic_id = $2")
        .bind(unit_id)
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Unit not found".into()))?;

    let mastery_level: i32 = sqlx::query_scalar(
        "SELECT mastery_level FROM user_unit_island_state WHERE user_id = $1 AND unit_id = $2",
    )
    .bind(auth.id)
    .bind(unit_id)
    .fetch_optional(&state.pool)
    .await?
    .unwrap_or(0);

    let mut existing = ensure_unit_review_questions(&state, &unit).await?;
    let fresh = query.fresh.unwrap_or(false);

    if (fresh || existing.is_empty())
        && auth.can_use_ai()
        && state
            .ai_rate_limiter
            .check_and_record(auth.id, auth.is_admin, AiActionKind::UnitReview)
            .await
            .is_ok()
    {
        if let Ok(ai) = resolve_runtime_ai_config(&state).await {
            let sys = "You are Sprout AI creating a short 3-question spaced-repetition recall quiz. Respond ONLY with valid JSON: {\"questions\":[{\"prompt\":\"...\",\"options\":[\"A\",\"B\",\"C\",\"D\"],\"correct_option\":0,\"explanation\":\"...\"}]}.";
            let user_p = format!(
                "Unit Title: {}\nSummary: {}\nGenerate 3 fresh, distinct multiple-choice review questions (4 options each, 0-based correct_option) to test active recall of this unit.",
                unit.title, unit.description
            );
            if let Ok(gen_set) = generate_json_with_documents::<GeneratedReviewSet>(
                &state.http,
                &ai.api_key,
                &ai.text_model_id,
                sys,
                &[],
                &user_p,
            )
            .await
            {
                let mut inserted = Vec::new();
                for item in gen_set.questions.into_iter().take(3) {
                    if item.options.len() < 2 || item.prompt.trim().is_empty() {
                        continue;
                    }
                    let c_idx = item
                        .correct_option
                        .clamp(0, (item.options.len() as i32) - 1);
                    let qid = Uuid::new_v4();
                    let row: UnitReviewQuestionRow = sqlx::query_as(
                        "INSERT INTO unit_review_questions (
                            id, unit_id, prompt, options, correct_option, explanation, is_ai_generated
                         )
                         VALUES ($1, $2, $3, $4, $5, $6, TRUE)
                         RETURNING *",
                    )
                    .bind(qid)
                    .bind(unit.id)
                    .bind(item.prompt.trim())
                    .bind(serde_json::to_value(&item.options).unwrap_or_else(|_| json!([])))
                    .bind(c_idx)
                    .bind(item.explanation.trim())
                    .fetch_one(&state.pool)
                    .await?;
                    inserted.push(row);
                }
                if !inserted.is_empty() {
                    let public_qs = inserted
                        .into_iter()
                        .map(|q| PublicReviewQuestionDto {
                            id: q.id,
                            prompt: q.prompt,
                            options: serde_json::from_value(q.options).unwrap_or_default(),
                            is_ai_generated: q.is_ai_generated,
                        })
                        .collect();
                    return Ok(Json(UnitReviewSetResponse {
                        unit_id: unit.id,
                        topic_id,
                        unit_title: unit.title,
                        summary_content: unit.description,
                        mastery_level,
                        is_fresh: true,
                        ai_provider: ai.text_model_id,
                        questions: public_qs,
                    }));
                }
            }
        }
    }

    if existing.is_empty() {
        return Err(AppError::NotFound(
            "No review questions available for this unit yet — add an exercise in Visual Studio or configure Gemini AI.".into(),
        ));
    }

    existing.truncate(3);
    let public_questions = existing
        .into_iter()
        .map(|q| PublicReviewQuestionDto {
            id: q.id,
            prompt: q.prompt,
            options: serde_json::from_value(q.options).unwrap_or_default(),
            is_ai_generated: q.is_ai_generated,
        })
        .collect();

    Ok(Json(UnitReviewSetResponse {
        unit_id: unit.id,
        topic_id,
        unit_title: unit.title,
        summary_content: unit.description,
        mastery_level,
        is_fresh: false,
        ai_provider: "curated".to_string(),
        questions: public_questions,
    }))
}

pub async fn submit_unit_review(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, unit_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<SubmitUnitReviewRequest>,
) -> Result<Json<SubmitUnitReviewResponse>, AppError> {
    if payload.answers.is_empty() {
        return Err(AppError::BadRequest("At least one answer is required".into()));
    }

    let mut tx = state.pool.begin().await?;

    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".into()))?;

    ensure_user_island_initialized(&mut tx, auth.id, topic_id, &topic.biome).await?;

    let unit_state: UserUnitIslandStateRow = sqlx::query_as(
        "SELECT * FROM user_unit_island_state
         WHERE user_id = $1 AND topic_id = $2 AND unit_id = $3 FOR UPDATE",
    )
    .bind(auth.id)
    .bind(topic_id)
    .bind(unit_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Unit not found".into()))?;

    let user: UserRow = sqlx::query_as("SELECT * FROM users WHERE id = $1 FOR UPDATE")
        .bind(auth.id)
        .fetch_one(&mut *tx)
        .await?;

    let question_rows: Vec<UnitReviewQuestionRow> = sqlx::query_as(
        "SELECT * FROM unit_review_questions WHERE unit_id = $1",
    )
    .bind(unit_id)
    .fetch_all(&mut *tx)
    .await?;

    let q_map: HashMap<Uuid, UnitReviewQuestionRow> =
        question_rows.into_iter().map(|q| (q.id, q)).collect();

    let mut results = Vec::with_capacity(payload.answers.len());
    let mut correct_count = 0usize;
    for ans in &payload.answers {
        let q = q_map
            .get(&ans.question_id)
            .ok_or_else(|| AppError::BadRequest("Question does not belong to this unit".into()))?;
        let is_correct = ans.selected_option == q.correct_option;
        if is_correct {
            correct_count += 1;
        }
        results.push(QuestionResultDto {
            question_id: q.id,
            selected_option: ans.selected_option,
            is_correct,
            explanation: q.explanation.clone(),
        });
    }

    let now = Utc::now();
    let outcome = evaluate_review(
        correct_count,
        payload.answers.len(),
        unit_state.mastery_level,
        user.review_streak,
    );

    let new_next_review_at = match outcome.next_interval_days {
        Some(days) => Some(now + Duration::days(days)),
        None => Some(unit_state.next_review_at.unwrap_or_else(|| now - Duration::hours(1))),
    };

    if outcome.passed {
        sqlx::query(
            "UPDATE user_unit_island_state
             SET mastery_level = $2,
                 last_reviewed_at = $3,
                 next_review_at = $4,
                 updated_at = NOW()
             WHERE id = $1",
        )
        .bind(unit_state.id)
        .bind(outcome.new_mastery)
        .bind(now)
        .bind(new_next_review_at)
        .execute(&mut *tx)
        .await?;

        // Sync with Quest Path SM-2 Mistake Reviews for this unit
        let days_ahead = outcome.next_interval_days.unwrap_or(1).max(1);
        sqlx::query(
            r#"
            UPDATE user_mistake_reviews m
            SET times_reviewed = times_reviewed + 1,
                next_review_at = GREATEST(next_review_at, $3)
            FROM levels l
            WHERE m.level_id = l.id
              AND m.user_id = $1
              AND l.unit_id = $2
              AND m.next_review_at <= NOW()
            "#,
        )
        .bind(auth.id)
        .bind(unit_id)
        .bind(now + Duration::days(days_ahead))
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query(
            "UPDATE user_unit_island_state
             SET mastery_level = $2,
                 next_review_at = COALESCE(next_review_at, $3),
                 updated_at = NOW()
             WHERE id = $1",
        )
        .bind(unit_state.id)
        .bind(outcome.new_mastery)
        .bind(new_next_review_at)
        .execute(&mut *tx)
        .await?;
    }

    let (island_wood, island_stone, island_shields): (i32, i32, i32) = sqlx::query_as(
        "UPDATE topic_enrollments
         SET island_wood = island_wood + $3,
             island_stone = island_stone + $4,
             total_xp = total_xp + $5,
             last_played_at = NOW()
         WHERE user_id = $1 AND topic_id = $2
         RETURNING island_wood, island_stone, island_shields",
    )
    .bind(auth.id)
    .bind(topic_id)
    .bind(outcome.wood_reward)
    .bind(outcome.stone_reward)
    .bind(outcome.xp_reward)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE users
         SET review_streak = $2,
             total_xp = total_xp + $3
         WHERE id = $1",
    )
    .bind(auth.id)
    .bind(outcome.new_streak)
    .bind(outcome.xp_reward)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(SubmitUnitReviewResponse {
        unit_id,
        topic_id,
        passed: outcome.passed,
        score_percent: outcome.score_percent,
        correct_count,
        total_count: payload.answers.len(),
        mastery_level: outcome.new_mastery,
        next_review_at: new_next_review_at,
        next_interval_days: outcome.next_interval_days,
        fog_cleared: outcome.passed,
        wood_reward: outcome.wood_reward,
        stone_reward: outcome.stone_reward,
        xp_reward: outcome.xp_reward,
        review_streak: outcome.new_streak,
        island_wood,
        island_stone,
        island_shields,
        results,
    }))
}

pub async fn clear_fog_with_shield(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, unit_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ClearFogWithShieldResponse>, AppError> {
    let mut tx = state.pool.begin().await?;

    let shields: i32 = sqlx::query_scalar(
        "SELECT island_shields FROM topic_enrollments
         WHERE user_id = $1 AND topic_id = $2 FOR UPDATE",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::Forbidden("Not enrolled in this topic".into()))?;

    if shields < 1 {
        return Err(AppError::BadRequest(
            "No Shields left on this island! Pass a Hard level to earn a Shield.".into(),
        ));
    }

    let unit_state: UserUnitIslandStateRow = sqlx::query_as(
        "SELECT * FROM user_unit_island_state
         WHERE user_id = $1 AND topic_id = $2 AND unit_id = $3 FOR UPDATE",
    )
    .bind(auth.id)
    .bind(topic_id)
    .bind(unit_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Unit island state not found".into()))?;

    let (shields_remaining, fog_shield_until): (i32, chrono::DateTime<Utc>) = sqlx::query_as(
        "UPDATE topic_enrollments
         SET island_shields = island_shields - 1,
             fog_shield_until = GREATEST(COALESCE(fog_shield_until, NOW()), NOW()) + INTERVAL '48 hours'
         WHERE user_id = $1 AND topic_id = $2
         RETURNING island_shields, fog_shield_until",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_one(&mut *tx)
    .await?;

    // Do NOT advance user_unit_island_state.next_review_at: Shields pause Fog for 48 hours
    // without skipping the spaced-repetition recall quiz.
    tx.commit().await?;

    Ok(Json(ClearFogWithShieldResponse {
        unit_id,
        topic_id,
        shields_remaining,
        next_review_at: unit_state.next_review_at.unwrap_or(fog_shield_until),
        fog_shield_until,
        fog_cleared: true,
        fog_paused: true,
    }))
}

pub async fn simulate_fog(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, unit_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Value>, AppError> {
    let mut tx = state.pool.begin().await?;
    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".into()))?;

    ensure_user_island_initialized(&mut tx, auth.id, topic_id, &topic.biome).await?;

    let past_due = Utc::now() - Duration::hours(48);
    sqlx::query(
        "UPDATE user_unit_island_state
         SET mastery_level = GREATEST(mastery_level, 1),
             next_review_at = $4,
             updated_at = NOW()
         WHERE user_id = $1 AND topic_id = $2 AND unit_id = $3",
    )
    .bind(auth.id)
    .bind(topic_id)
    .bind(unit_id)
    .bind(past_due)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(json!({
        "unit_id": unit_id,
        "next_review_at": past_due,
        "is_foggy": true
    })))
}

pub async fn create_island_structure(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
    Json(payload): Json<CreateIslandStructureRequest>,
) -> Result<(StatusCode, Json<CreateIslandStructureResponse>), AppError> {
    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::BadRequest("Structure title is required".into()));
    }
    let summary_content = if payload.summary_content.trim().is_empty() {
        "A custom scenic landmark built with collected island materials.".to_string()
    } else {
        payload.summary_content.trim().to_string()
    };

    let mut tx = state.pool.begin().await?;

    let (wood, stone): (i32, i32) = sqlx::query_as(
        "SELECT island_wood, island_stone FROM topic_enrollments
         WHERE user_id = $1 AND topic_id = $2 FOR UPDATE",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::Forbidden("Not enrolled in this topic".into()))?;

    let custom_model: Option<Custom3dModelRow> = match payload.custom_model_id {
        Some(mid) => Some(
            sqlx::query_as("SELECT * FROM custom_3d_models WHERE id = $1")
                .bind(mid)
                .fetch_optional(&mut *tx)
                .await?
                .ok_or_else(|| AppError::NotFound("Selected 3D model not found".into()))?,
        ),
        None => None,
    };

    let building_type = if payload.building_type.trim().is_empty() {
        "gazebo".to_string()
    } else {
        payload.building_type.trim().to_string()
    };

    let (wood_cost, stone_cost) = match &custom_model {
        Some(m) => (m.wood_cost, m.stone_cost),
        None => built_in_cost(&building_type),
    };

    if wood < wood_cost || stone < stone_cost {
        return Err(AppError::BadRequest(format!(
            "Not enough materials! Need {} Wood and {} Stone (you have {} Wood, {} Stone).",
            wood_cost, stone_cost, wood, stone
        )));
    }

    let (island_wood, island_stone): (i32, i32) = sqlx::query_as(
        "UPDATE topic_enrollments
         SET island_wood = island_wood - $3,
             island_stone = island_stone - $4
         WHERE user_id = $1 AND topic_id = $2
         RETURNING island_wood, island_stone",
    )
    .bind(auth.id)
    .bind(topic_id)
    .bind(wood_cost)
    .bind(stone_cost)
    .fetch_one(&mut *tx)
    .await?;

    let mut existing_coords: Vec<(f32, f32)> = sqlx::query_as(
        "SELECT position_x, position_z FROM user_unit_island_state WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_all(&mut *tx)
    .await?;

    let structure_coords: Vec<(f32, f32)> = sqlx::query_as(
        "SELECT position_x, position_z FROM user_island_structures WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_all(&mut *tx)
    .await?;
    existing_coords.extend(structure_coords);

    let (pos_x, pos_y, pos_z) = match (payload.position_x, payload.position_z) {
        (Some(x), Some(z)) if x.is_finite() && z.is_finite() => {
            let y = payload
                .position_y
                .filter(|v| v.is_finite())
                .map(|v| v.clamp(0.0, 2.5))
                .unwrap_or(0.31);
            (x.clamp(-7.6, 7.6), y, z.clamp(-6.8, 6.8))
        }
        _ => pick_open_island_spot(&existing_coords),
    };

    let inserted: UserIslandStructureRow = sqlx::query_as(
        "INSERT INTO user_island_structures (
            id, user_id, topic_id, title, summary_content, building_type, custom_model_id,
            position_x, position_y, position_z, wood_cost, stone_cost
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(auth.id)
    .bind(topic_id)
    .bind(&title)
    .bind(&summary_content)
    .bind(&building_type)
    .bind(custom_model.as_ref().map(|m| m.id))
    .bind(pos_x)
    .bind(pos_y)
    .bind(pos_z)
    .bind(wood_cost)
    .bind(stone_cost)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    let r2_base = get_r2_base(&state).await;
    Ok((
        StatusCode::CREATED,
        Json(CreateIslandStructureResponse {
            structure: IslandStructureDto {
                id: inserted.id,
                topic_id: inserted.topic_id,
                title: inserted.title,
                summary_content: inserted.summary_content,
                building_type: inserted.building_type,
                custom_model_id: inserted.custom_model_id,
                custom_model_url: custom_model
                    .as_ref()
                    .map(|m| resolve_stored_image_url(&m.storage_ref, r2_base.as_deref())),
                custom_model_scale: custom_model.as_ref().map(|m| m.scale),
                custom_model_y_offset: custom_model.as_ref().map(|m| m.y_offset),
                position_x: inserted.position_x,
                position_y: inserted.position_y,
                position_z: inserted.position_z,
                wood_cost: inserted.wood_cost,
                stone_cost: inserted.stone_cost,
            },
            wood_spent: wood_cost,
            stone_spent: stone_cost,
            island_wood,
            island_stone,
        }),
    ))
}

pub async fn update_structure_position(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(structure_id): Path<Uuid>,
    Json(payload): Json<UpdatePositionRequest>,
) -> Result<Json<Value>, AppError> {
    if !payload.position_x.is_finite()
        || !payload.position_y.is_finite()
        || !payload.position_z.is_finite()
    {
        return Err(AppError::BadRequest("Position coordinates must be finite".into()));
    }

    let pos_x = payload.position_x.clamp(-7.6, 7.6);
    let pos_y = payload.position_y.clamp(0.0, 2.5);
    let pos_z = payload.position_z.clamp(-6.8, 6.8);

    let res = sqlx::query(
        "UPDATE user_island_structures
         SET position_x = $3, position_y = $4, position_z = $5
         WHERE id = $1 AND user_id = $2",
    )
    .bind(structure_id)
    .bind(auth.id)
    .bind(pos_x)
    .bind(pos_y)
    .bind(pos_z)
    .execute(&state.pool)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Structure not found".into()));
    }

    Ok(Json(json!({
        "structure_id": structure_id,
        "position_x": pos_x,
        "position_y": pos_y,
        "position_z": pos_z
    })))
}

pub async fn delete_island_structure(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(structure_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let mut tx = state.pool.begin().await?;

    let row: UserIslandStructureRow = sqlx::query_as(
        "DELETE FROM user_island_structures WHERE id = $1 AND user_id = $2 RETURNING *",
    )
    .bind(structure_id)
    .bind(auth.id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Structure not found".into()))?;

    let (island_wood, island_stone): (i32, i32) = sqlx::query_as(
        "UPDATE topic_enrollments
         SET island_wood = island_wood + $3,
             island_stone = island_stone + $4
         WHERE user_id = $1 AND topic_id = $2
         RETURNING island_wood, island_stone",
    )
    .bind(auth.id)
    .bind(row.topic_id)
    .bind(row.wood_cost.max(0))
    .bind(row.stone_cost.max(0))
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(json!({
        "deleted_structure_id": row.id,
        "topic_id": row.topic_id,
        "wood_refunded": row.wood_cost,
        "stone_refunded": row.stone_cost,
        "island_wood": island_wood,
        "island_stone": island_stone
    })))
}

pub async fn add_island_decor(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
    Json(payload): Json<AddIslandDecorRequest>,
) -> Result<(StatusCode, Json<IslandDecorDto>), AppError> {
    let asset = payload.asset_type.trim().to_ascii_lowercase();
    if !ALLOWED_DECOR_ASSETS.contains(&asset.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Unsupported nature/prop asset '{}'",
            payload.asset_type
        )));
    }
    if !payload.position_x.is_finite()
        || !payload.position_y.is_finite()
        || !payload.position_z.is_finite()
    {
        return Err(AppError::BadRequest("Coordinates must be finite".into()));
    }

    let enrolled: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM topic_enrollments WHERE user_id = $1 AND topic_id = $2)",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_one(&state.pool)
    .await?;
    if !enrolled {
        return Err(AppError::Forbidden("Not enrolled in this topic".into()));
    }

    let row: IslandDecorDto = sqlx::query_as(
        "INSERT INTO user_island_decor (
            id, user_id, topic_id, asset_type, position_x, position_y, position_z, rotation_y, scale
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING id, topic_id, asset_type, position_x, position_y, position_z, rotation_y, scale",
    )
    .bind(Uuid::new_v4())
    .bind(auth.id)
    .bind(topic_id)
    .bind(&asset)
    .bind(payload.position_x.clamp(-7.8, 7.8))
    .bind(payload.position_y.clamp(-0.3, 2.5))
    .bind(payload.position_z.clamp(-7.0, 7.0))
    .bind(payload.rotation_y.filter(|v| v.is_finite()).unwrap_or(0.0))
    .bind(
        payload
            .scale
            .filter(|v| v.is_finite())
            .unwrap_or(1.0)
            .clamp(0.4, 2.2),
    )
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn update_island_decor(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(decor_id): Path<Uuid>,
    Json(payload): Json<UpdateIslandDecorRequest>,
) -> Result<Json<IslandDecorDto>, AppError> {
    if !payload.position_x.is_finite()
        || !payload.position_y.is_finite()
        || !payload.position_z.is_finite()
    {
        return Err(AppError::BadRequest("Coordinates must be finite".into()));
    }

    let row: IslandDecorDto = sqlx::query_as(
        "UPDATE user_island_decor
         SET position_x = $3,
             position_y = $4,
             position_z = $5,
             rotation_y = COALESCE($6, rotation_y),
             scale = COALESCE($7, scale)
         WHERE id = $1 AND user_id = $2
         RETURNING id, topic_id, asset_type, position_x, position_y, position_z, rotation_y, scale",
    )
    .bind(decor_id)
    .bind(auth.id)
    .bind(payload.position_x.clamp(-7.8, 7.8))
    .bind(payload.position_y.clamp(-0.3, 2.5))
    .bind(payload.position_z.clamp(-7.0, 7.0))
    .bind(payload.rotation_y.filter(|v| v.is_finite()))
    .bind(
        payload
            .scale
            .filter(|v| v.is_finite())
            .map(|s| s.clamp(0.4, 2.2)),
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Island decor not found".into()))?;

    Ok(Json(row))
}

pub async fn delete_island_decor(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(decor_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let res = sqlx::query("DELETE FROM user_island_decor WHERE id = $1 AND user_id = $2")
        .bind(decor_id)
        .bind(auth.id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Island decor not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

fn to_model_dto(row: Custom3dModelRow, r2_base: Option<&str>) -> Custom3dModelDto {
    Custom3dModelDto {
        id: row.id,
        name: row.name,
        description: row.description,
        file_name: row.file_name,
        model_url: resolve_stored_image_url(&row.storage_ref, r2_base),
        original_file_name: row.original_file_name,
        mime_type: row.mime_type,
        file_size_bytes: row.file_size_bytes,
        wood_cost: row.wood_cost,
        stone_cost: row.stone_cost,
        scale: row.scale,
        y_offset: row.y_offset,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn validate_model_params(
    name: &str,
    wood_cost: i32,
    stone_cost: i32,
    scale: f32,
    y_offset: f32,
) -> Result<String, AppError> {
    let clean_name = name.trim().to_string();
    if clean_name.is_empty() {
        return Err(AppError::BadRequest("Model name cannot be empty".into()));
    }
    if wood_cost < 0 || stone_cost < 0 {
        return Err(AppError::BadRequest("Wood and stone costs must be >= 0".into()));
    }
    if !(0.1..=10.0).contains(&scale) || scale.is_nan() {
        return Err(AppError::BadRequest("Scale must be between 0.1 and 10.0".into()));
    }
    if !(-5.0..=5.0).contains(&y_offset) || y_offset.is_nan() {
        return Err(AppError::BadRequest("Y offset must be between -5.0 and 5.0".into()));
    }
    Ok(clean_name)
}

pub async fn get_structure_catalog(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> Result<Json<StructureCatalogResponse>, AppError> {
    let models: Vec<Custom3dModelRow> =
        sqlx::query_as("SELECT * FROM custom_3d_models ORDER BY created_at DESC")
            .fetch_all(&state.pool)
            .await?;
    let r2_base = get_r2_base(&state).await;

    Ok(Json(StructureCatalogResponse {
        built_in: built_in_blueprints(),
        custom_models: models
            .into_iter()
            .map(|m| to_model_dto(m, r2_base.as_deref()))
            .collect(),
    }))
}

pub async fn list_custom_3d_models(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> Result<Json<Vec<Custom3dModelDto>>, AppError> {
    let models: Vec<Custom3dModelRow> =
        sqlx::query_as("SELECT * FROM custom_3d_models ORDER BY created_at DESC")
            .fetch_all(&state.pool)
            .await?;
    let r2_base = get_r2_base(&state).await;

    Ok(Json(
        models
            .into_iter()
            .map(|m| to_model_dto(m, r2_base.as_deref()))
            .collect(),
    ))
}

pub async fn upload_custom_3d_model(
    State(state): State<AppState>,
    _admin: AdminUser,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Custom3dModelDto>), AppError> {
    let mut name: Option<String> = None;
    let mut description = String::new();
    let mut wood_cost: i32 = 25;
    let mut stone_cost: i32 = 15;
    let mut scale: f32 = 1.0;
    let mut y_offset: f32 = 0.0;
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut original_file_name: Option<String> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Invalid multipart upload: {e}")))?
    {
        match field.name().unwrap_or_default() {
            "name" => name = Some(field.text().await.unwrap_or_default()),
            "description" => description = field.text().await.unwrap_or_default().trim().to_string(),
            "wood_cost" => {
                wood_cost = field
                    .text()
                    .await
                    .unwrap_or_default()
                    .trim()
                    .parse::<i32>()
                    .map_err(|_| AppError::BadRequest("Invalid wood_cost".into()))?;
            }
            "stone_cost" => {
                stone_cost = field
                    .text()
                    .await
                    .unwrap_or_default()
                    .trim()
                    .parse::<i32>()
                    .map_err(|_| AppError::BadRequest("Invalid stone_cost".into()))?;
            }
            "scale" => {
                let txt = field.text().await.unwrap_or_default();
                if !txt.trim().is_empty() {
                    scale = txt
                        .trim()
                        .parse::<f32>()
                        .map_err(|_| AppError::BadRequest("Invalid scale".into()))?;
                }
            }
            "y_offset" => {
                let txt = field.text().await.unwrap_or_default();
                if !txt.trim().is_empty() {
                    y_offset = txt
                        .trim()
                        .parse::<f32>()
                        .map_err(|_| AppError::BadRequest("Invalid y_offset".into()))?;
                }
            }
            "file" => {
                original_file_name = field.file_name().map(|s| s.to_string());
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Failed reading 3D file: {e}")))?;
                if bytes.len() > MAX_MODEL_BYTES {
                    return Err(AppError::BadRequest("3D model exceeds 20 MB limit".into()));
                }
                file_bytes = Some(bytes.to_vec());
            }
            _ => {}
        }
    }

    let raw_bytes =
        file_bytes.ok_or_else(|| AppError::BadRequest("A .glb or .gltf file is required".into()))?;
    if raw_bytes.is_empty() {
        return Err(AppError::BadRequest("Uploaded 3D file is empty".into()));
    }

    let orig_name = original_file_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::BadRequest("Uploaded file must include a filename".into()))?;

    let lower = orig_name.to_lowercase();
    let (ext, mime_type) = if lower.ends_with(".glb") {
        ("glb", "model/gltf-binary")
    } else if lower.ends_with(".gltf") {
        ("gltf", "model/gltf+json")
    } else {
        return Err(AppError::BadRequest(
            "Only .glb and .gltf 3D models are supported".into(),
        ));
    };

    let default_title = orig_name
        .rsplit_once('.')
        .map(|(stem, _)| stem.to_string())
        .unwrap_or_else(|| orig_name.clone());
    let clean_name = validate_model_params(
        name.as_deref().unwrap_or(&default_title),
        wood_cost,
        stone_cost,
        scale,
        y_offset,
    )?;

    let model_uuid = Uuid::new_v4();
    let stored_file_name = format!("{model_uuid}.{ext}");
    let storage_ref =
        save_stored_asset(&state, "models", &stored_file_name, &raw_bytes, mime_type).await?;
    let size_bytes = raw_bytes.len() as i64;

    let row: Custom3dModelRow = sqlx::query_as(
        "INSERT INTO custom_3d_models (
            id, name, description, file_name, storage_ref, original_file_name, mime_type,
            file_size_bytes, wood_cost, stone_cost, scale, y_offset
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         RETURNING *",
    )
    .bind(model_uuid)
    .bind(clean_name)
    .bind(description)
    .bind(&stored_file_name)
    .bind(&storage_ref)
    .bind(&orig_name)
    .bind(mime_type)
    .bind(size_bytes)
    .bind(wood_cost)
    .bind(stone_cost)
    .bind(scale)
    .bind(y_offset)
    .fetch_one(&state.pool)
    .await?;

    let r2_base = get_r2_base(&state).await;
    Ok((
        StatusCode::CREATED,
        Json(to_model_dto(row, r2_base.as_deref())),
    ))
}

pub async fn update_custom_3d_model(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(model_id): Path<Uuid>,
    Json(payload): Json<UpdateCustom3dModelRequest>,
) -> Result<Json<Custom3dModelDto>, AppError> {
    let scale = payload.scale.unwrap_or(1.0);
    let y_offset = payload.y_offset.unwrap_or(0.0);
    let clean_name = validate_model_params(
        &payload.name,
        payload.wood_cost,
        payload.stone_cost,
        scale,
        y_offset,
    )?;

    let updated: Custom3dModelRow = sqlx::query_as(
        "UPDATE custom_3d_models
         SET name = $1, description = $2, wood_cost = $3, stone_cost = $4,
             scale = $5, y_offset = $6, updated_at = NOW()
         WHERE id = $7
         RETURNING *",
    )
    .bind(clean_name)
    .bind(payload.description.trim())
    .bind(payload.wood_cost)
    .bind(payload.stone_cost)
    .bind(scale)
    .bind(y_offset)
    .bind(model_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("3D model not found".into()))?;

    let r2_base = get_r2_base(&state).await;
    Ok(Json(to_model_dto(updated, r2_base.as_deref())))
}

pub async fn delete_custom_3d_model(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(model_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let deleted: Option<Custom3dModelRow> =
        sqlx::query_as("DELETE FROM custom_3d_models WHERE id = $1 RETURNING *")
            .bind(model_id)
            .fetch_optional(&state.pool)
            .await?;

    let row = deleted.ok_or_else(|| AppError::NotFound("3D model not found".into()))?;
    delete_stored_image_best_effort(&state, &row.storage_ref).await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn serve_local_model(
    State(state): State<AppState>,
    Path(file_name): Path<String>,
) -> Result<Response<Body>, AppError> {
    if file_name.is_empty()
        || file_name.contains("..")
        || file_name.contains('/')
        || file_name.contains('\\')
        || !file_name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    {
        return Err(AppError::BadRequest("Invalid model file name".into()));
    }

    let path = PathBuf::from(&state.config.storage_dir)
        .join("models")
        .join(&file_name);

    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| AppError::NotFound("3D model file not found".into()))?;

    let content_type = if file_name.to_lowercase().ends_with(".gltf") {
        "model/gltf+json"
    } else {
        "model/gltf-binary"
    };

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .body(Body::from(bytes))
        .unwrap())
}
