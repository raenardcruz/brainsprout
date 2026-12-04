use axum::{
    extract::{Path, State},
    Json,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::{AuthUser, EducatorAiUser, EducatorUser},
    models::{
        curriculum::{
            normalize_level_content, resolve_content_media_urls, LevelContentJson,
            PortableLevelJson, PortableTopicJson, PortableUnitJson,
        },
        topic::{
            CreateTopicRequest, LevelRow, LevelWithProgressDto, PublishTopicRequest,
            TopicDetailDto, TopicDocumentMetaDto, TopicRow, TopicSummaryDto, UnitRow,
            UnitWithLevelsDto, UpdateTopicTagsRequest,
        },
    },
    services::{
        ai_rate_limit::AiActionKind,
        documents::validate_and_prepare_documents,
        gemini::resolve_runtime_ai_config,
        generation_jobs::GenerationJobSnapshot,
        generator::{
            create_topic_and_start_background, create_topic_with_progress, process_level_image,
            retry_unit_generation, sync_topic_tags_tx,
        },
        storage::{delete_stored_image_best_effort, resolve_stored_image_url},
        topic_improvement::{
            apply_topic_improvement, suggest_topic_improvement, ApplyTopicImprovementRequest,
            ApplyTopicImprovementResponse, SuggestTopicImprovementRequest,
            SuggestTopicImprovementResponse,
        },
    },
    state::AppState,
};

pub async fn list_topics(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<TopicSummaryDto>>, AppError> {
    #[derive(sqlx::FromRow)]
    struct Row {
        id: Uuid,
        creator_id: Uuid,
        creator_username: String,
        role: String,
        title: String,
        prompt: String,
        description: String,
        difficulty: String,
        icon_emoji: String,
        accent_color: String,
        learning_goal: String,
        activity_mode: String,
        biome: String,
        age_band: String,
        source_type: String,
        document_count: i64,
        generation_status: String,
        quality_score: Option<i32>,
        quality_report: Option<Value>,
        share_code: String,
        share_link_enabled: bool,
        is_public: bool,
        visibility: String,
        published_at: Option<chrono::DateTime<chrono::Utc>>,
        tags: Vec<String>,
        total_units: i64,
        ready_units: i64,
        total_levels: i64,
        levels_completed: i32,
        total_xp: i32,
        total_score: i32,
        island_wood: i32,
        island_stone: i32,
        island_shields: i32,
        due_mistakes_count: i64,
        last_played_at: Option<chrono::DateTime<chrono::Utc>>,
        created_at: chrono::DateTime<chrono::Utc>,
    }

    let rows: Vec<Row> = sqlx::query_as(
        r#"
        SELECT
            t.id,
            t.creator_id,
            c.username AS creator_username,
            e.role,
            t.title,
            t.prompt,
            t.description,
            t.difficulty,
            t.icon_emoji,
            t.accent_color,
            t.learning_goal,
            t.activity_mode,
            t.biome,
            t.age_band,
            t.source_type,
            (SELECT COUNT(*) FROM topic_documents d WHERE d.topic_id = t.id) AS document_count,
            t.generation_status,
            t.quality_score,
            t.quality_report,
            t.share_code,
            t.share_link_enabled,
            t.is_public,
            t.visibility,
            t.published_at,
            ARRAY(
                SELECT tg.name
                FROM topic_tags tt
                JOIN tags tg ON tg.id = tt.tag_id
                WHERE tt.topic_id = t.id
                ORDER BY tg.name ASC
            ) AS tags,
            (SELECT COUNT(*) FROM units u WHERE u.topic_id = t.id) AS total_units,
            (SELECT COUNT(*) FROM units u WHERE u.topic_id = t.id AND u.generation_status = 'ready') AS ready_units,
            (SELECT COUNT(*) FROM levels l WHERE l.topic_id = t.id) AS total_levels,
            e.levels_completed,
            e.total_xp,
            e.total_score,
            e.island_wood,
            e.island_stone,
            e.island_shields,
            (SELECT COUNT(*) FROM user_mistake_reviews m WHERE m.topic_id = t.id AND m.user_id = $1 AND m.next_review_at <= NOW()) AS due_mistakes_count,
            e.last_played_at,
            t.created_at
        FROM topic_enrollments e
        JOIN topics t ON t.id = e.topic_id
        JOIN users c ON c.id = t.creator_id
        WHERE e.user_id = $1
          AND (t.account_id = $2 OR t.visibility = 'public' OR e.role IN ('shared', 'assigned'))
        ORDER BY COALESCE(e.last_played_at, t.created_at) DESC
        "#,
    )
    .bind(auth.id)
    .bind(auth.account_id)
    .fetch_all(&state.pool)
    .await?;

    let dtos = rows
        .into_iter()
        .map(|r| TopicSummaryDto {
            id: r.id,
            creator_id: r.creator_id,
            creator_username: r.creator_username,
            role: r.role,
            title: r.title,
            prompt: r.prompt,
            description: r.description,
            difficulty: r.difficulty,
            icon_emoji: r.icon_emoji,
            accent_color: r.accent_color,
            learning_goal: r.learning_goal,
            activity_mode: r.activity_mode,
            biome: r.biome,
            age_band: r.age_band,
            source_type: r.source_type,
            document_count: r.document_count,
            generation_status: r.generation_status,
            quality_score: r.quality_score,
            quality_report: r.quality_report,
            share_code: r.share_code,
            share_link_enabled: r.share_link_enabled,
            is_public: r.is_public,
            visibility: r.visibility,
            published_at: r.published_at,
            tags: r.tags,
            total_units: r.total_units,
            ready_units: r.ready_units,
            total_levels: r.total_levels,
            levels_completed: r.levels_completed,
            total_xp: r.total_xp,
            total_score: r.total_score,
            island_wood: r.island_wood,
            island_stone: r.island_stone,
            island_shields: r.island_shields,
            due_mistakes_count: r.due_mistakes_count,
            last_played_at: r.last_played_at,
            created_at: r.created_at,
        })
        .collect();

    Ok(Json(dtos))
}

pub async fn create_topic(
    State(state): State<AppState>,
    EducatorAiUser(auth): EducatorAiUser,
    Json(req): Json<CreateTopicRequest>,
) -> Result<Json<TopicRow>, AppError> {
    state
        .ai_rate_limiter
        .check_and_record(auth.id, auth.is_admin, AiActionKind::TopicGeneration)
        .await?;
    let topic = create_topic_and_start_background(&state, auth.id, req).await?;
    Ok(Json(topic))
}

pub async fn create_topic_job(
    State(state): State<AppState>,
    EducatorAiUser(auth): EducatorAiUser,
    Json(req): Json<CreateTopicRequest>,
) -> Result<Json<GenerationJobSnapshot>, AppError> {
    state
        .ai_rate_limiter
        .check_and_record(auth.id, auth.is_admin, AiActionKind::TopicGeneration)
        .await?;

    let prepared_docs = validate_and_prepare_documents(&req.documents)?;
    if prepared_docs.is_empty() && req.prompt.trim().len() < 3 {
        return Err(AppError::BadRequest(
            "Please enter what you want to learn (at least 3 characters) or upload a source file."
                .to_string(),
        ));
    }
    let _ = resolve_runtime_ai_config(&state).await?;

    let snapshot = state.gen_jobs.create_job(auth.id).await;
    let job_id = snapshot.job_id;
    let state_bg = state.clone();
    let user_id = auth.id;

    tokio::spawn(async move {
        if let Err(err) = create_topic_with_progress(&state_bg, user_id, req, Some(job_id)).await {
            if let Ok(curr) = state_bg.gen_jobs.get_snapshot(job_id, user_id, true).await {
                if curr.status == "running" {
                    let step_key = curr.current_step.clone();
                    state_bg
                        .gen_jobs
                        .fail_job(job_id, &step_key, &err.to_string())
                        .await;
                }
            }
        }
    });

    Ok(Json(snapshot))
}

pub async fn get_topic_job(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(job_id): Path<Uuid>,
) -> Result<Json<GenerationJobSnapshot>, AppError> {
    let snapshot = state
        .gen_jobs
        .get_snapshot(job_id, auth.id, auth.is_admin)
        .await?;
    Ok(Json(snapshot))
}

pub async fn get_topic(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
) -> Result<Json<TopicDetailDto>, AppError> {
    #[derive(sqlx::FromRow)]
    struct TopicJoined {
        id: Uuid,
        creator_id: Uuid,
        creator_username: String,
        role: String,
        title: String,
        prompt: String,
        description: String,
        difficulty: String,
        icon_emoji: String,
        accent_color: String,
        learning_goal: String,
        activity_mode: String,
        biome: String,
        age_band: String,
        source_type: String,
        generation_status: String,
        quality_score: Option<i32>,
        quality_report: Option<Value>,
        share_code: String,
        share_link_enabled: bool,
        is_public: bool,
        visibility: String,
        published_at: Option<chrono::DateTime<chrono::Utc>>,
        tags: Vec<String>,
        enrollment_xp: i32,
        enrollment_score: i32,
        levels_completed: i32,
        island_wood: i32,
        island_stone: i32,
        island_shields: i32,
    }

    let topic: TopicJoined = sqlx::query_as(
        r#"
        SELECT
            t.id, t.creator_id, c.username AS creator_username, e.role,
            t.title, t.prompt, t.description, t.difficulty, t.icon_emoji,
            t.accent_color, t.learning_goal, t.activity_mode, t.biome, t.age_band, t.source_type,
            t.generation_status, t.quality_score, t.quality_report, t.share_code,
            t.share_link_enabled,
            t.is_public,
            t.visibility,
            t.published_at,
            ARRAY(
                SELECT tg.name
                FROM topic_tags tt
                JOIN tags tg ON tg.id = tt.tag_id
                WHERE tt.topic_id = t.id
                ORDER BY tg.name ASC
            ) AS tags,
            e.total_xp AS enrollment_xp,
            e.total_score AS enrollment_score,
            e.levels_completed,
            e.island_wood,
            e.island_stone,
            e.island_shields
        FROM topic_enrollments e
        JOIN topics t ON t.id = e.topic_id
        JOIN users c ON c.id = t.creator_id
        WHERE e.user_id = $1 AND e.topic_id = $2
        "#,
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Topic not found in your library".to_string()))?;

    let documents: Vec<TopicDocumentMetaDto> = sqlx::query_as(
        "SELECT id, filename, mime_type, size_bytes FROM topic_documents WHERE topic_id = $1 ORDER BY created_at ASC",
    )
    .bind(topic_id)
    .fetch_all(&state.pool)
    .await?;

    let due_mistakes: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM user_mistake_reviews WHERE user_id = $1 AND topic_id = $2 AND next_review_at <= NOW()",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_one(&state.pool)
    .await?;

    let units: Vec<UnitRow> =
        sqlx::query_as("SELECT * FROM units WHERE topic_id = $1 ORDER BY order_index ASC")
            .bind(topic_id)
            .fetch_all(&state.pool)
            .await?;

    let levels: Vec<LevelRow> = sqlx::query_as(
        r#"
        SELECT l.*
        FROM levels l
        JOIN units u ON u.id = l.unit_id
        WHERE l.topic_id = $1
        ORDER BY u.order_index ASC, l.order_index ASC
        "#,
    )
    .bind(topic_id)
    .fetch_all(&state.pool)
    .await?;

    #[derive(sqlx::FromRow)]
    struct ProgRow {
        level_id: Uuid,
        completed: bool,
        best_score: i32,
        best_accuracy: f32,
        stars: i32,
        xp_earned: i32,
        attempts: i32,
        island_reward_claimed: bool,
    }

    let progress_rows: Vec<ProgRow> = sqlx::query_as(
        "SELECT level_id, completed, best_score, best_accuracy, stars, xp_earned, attempts, island_reward_claimed FROM user_level_progress WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_all(&state.pool)
    .await?;

    let (r2_public_base_url,): (Option<String>,) =
        sqlx::query_as("SELECT r2_public_base_url FROM app_settings WHERE id = 1")
            .fetch_one(&state.pool)
            .await?;

    // Compute sequential unlock state: first incomplete ready level is unlocked, plus all completed levels
    let mut prev_completed = true;
    let mut unit_dtos = Vec::with_capacity(units.len());

    for unit in units {
        let unit_ready = unit.generation_status == "ready";
        let unit_levels: Vec<LevelRow> = levels
            .iter()
            .filter(|l| l.unit_id == unit.id)
            .cloned()
            .collect();

        let mut level_dtos = Vec::with_capacity(unit_levels.len());
        for lvl in unit_levels {
            let prog = progress_rows.iter().find(|p| p.level_id == lvl.id);
            let completed = prog.map(|p| p.completed).unwrap_or(false);
            let unlocked = unit_ready && lvl.content_json.is_some() && (completed || prev_completed);
            prev_completed = completed;
            let resolved_image_url = lvl
                .image_url
                .map(|u| resolve_stored_image_url(&u, r2_public_base_url.as_deref()));

            let resolved_content_json = lvl.content_json.map(|raw_val| {
                if let Ok(mut parsed) = serde_json::from_value::<LevelContentJson>(raw_val.clone()) {
                    normalize_level_content(&mut parsed);
                    resolve_content_media_urls(&mut parsed, &|u| {
                        resolve_stored_image_url(u, r2_public_base_url.as_deref())
                    });
                    serde_json::to_value(parsed).unwrap_or(raw_val)
                } else {
                    raw_val
                }
            });

            level_dtos.push(LevelWithProgressDto {
                id: lvl.id,
                unit_id: lvl.unit_id,
                order_index: lvl.order_index,
                title: lvl.title,
                subtitle: lvl.subtitle,
                level_type: lvl.level_type,
                difficulty: lvl.difficulty,
                xp_reward: lvl.xp_reward,
                needs_image: lvl.needs_image,
                image_prompt: lvl.image_prompt,
                image_url: resolved_image_url,
                image_status: lvl.image_status,
                content_json: resolved_content_json,
                unlocked,
                completed,
                best_score: prog.map(|p| p.best_score).unwrap_or(0),
                best_accuracy: prog.map(|p| p.best_accuracy).unwrap_or(0.0),
                stars: prog.map(|p| p.stars).unwrap_or(0),
                xp_earned: prog.map(|p| p.xp_earned).unwrap_or(0),
                attempts: prog.map(|p| p.attempts).unwrap_or(0),
                island_reward_claimed: prog.map(|p| p.island_reward_claimed).unwrap_or(false),
            });
        }

        unit_dtos.push(UnitWithLevelsDto {
            id: unit.id,
            order_index: unit.order_index,
            title: unit.title,
            description: unit.description,
            color_theme: unit.color_theme,
            building_type: unit.building_type,
            learning_objectives: unit.learning_objectives,
            generation_status: unit.generation_status,
            generation_stage: unit.generation_stage,
            generation_error: unit.generation_error,
            quality_score: unit.quality_score,
            quality_report: unit.quality_report,
            levels: level_dtos,
        });
    }

    Ok(Json(TopicDetailDto {
        id: topic.id,
        creator_id: topic.creator_id,
        creator_username: topic.creator_username,
        role: topic.role,
        title: topic.title,
        prompt: topic.prompt,
        description: topic.description,
        difficulty: topic.difficulty,
        icon_emoji: topic.icon_emoji,
        accent_color: topic.accent_color,
        learning_goal: topic.learning_goal,
        activity_mode: topic.activity_mode,
        biome: topic.biome,
        age_band: topic.age_band,
        source_type: topic.source_type,
        generation_status: topic.generation_status,
        quality_score: topic.quality_score,
        quality_report: topic.quality_report,
        share_code: topic.share_code,
        share_link_enabled: topic.share_link_enabled,
        is_public: topic.is_public,
        visibility: topic.visibility,
        published_at: topic.published_at,
        tags: topic.tags,
        enrollment_xp: topic.enrollment_xp,
        enrollment_score: topic.enrollment_score,
        levels_completed: topic.levels_completed,
        island_wood: topic.island_wood,
        island_stone: topic.island_stone,
        island_shields: topic.island_shields,
        due_mistakes_count: due_mistakes.0,
        documents,
        units: unit_dtos,
    }))
}

pub async fn get_topic_json(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let detail = get_topic(State(state), auth, Path(topic_id)).await?.0;
    let portable = PortableTopicJson {
        schema_version: 2,
        title: detail.title,
        description: detail.description,
        difficulty: detail.difficulty,
        icon_emoji: detail.icon_emoji,
        accent_color: detail.accent_color,
        biome: detail.biome,
        learning_goal: detail.learning_goal,
        activity_mode: detail.activity_mode,
        tags: detail.tags,
        units: detail
            .units
            .into_iter()
            .map(|u| PortableUnitJson {
                order_index: u.order_index,
                title: u.title,
                description: u.description,
                color_theme: u.color_theme,
                building_type: u.building_type,
                learning_objectives: serde_json::from_value(u.learning_objectives)
                    .unwrap_or_default(),
                levels: u
                    .levels
                    .into_iter()
                    .map(|l| {
                        let parsed = l
                            .content_json
                            .and_then(|v| serde_json::from_value::<LevelContentJson>(v).ok());
                        PortableLevelJson {
                            order_index: l.order_index,
                            title: l.title,
                            subtitle: l.subtitle,
                            level_type: l.level_type,
                            difficulty: l.difficulty,
                            xp_reward: l.xp_reward,
                            image_url: l.image_url,
                            content_json: parsed,
                            concept_cards: vec![],
                            exercises: vec![],
                        }
                    })
                    .collect(),
            })
            .collect(),
    };
    Ok(Json(serde_json::to_value(portable).unwrap_or_else(|_| json!({}))))
}

pub async fn delete_topic(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let topic: Option<TopicRow> = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?;

    let topic = topic.ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    if topic.creator_id == auth.id {
        let img_urls: Vec<(Option<String>,)> =
            sqlx::query_as("SELECT image_url FROM levels WHERE topic_id = $1 AND image_url IS NOT NULL")
                .bind(topic_id)
                .fetch_all(&state.pool)
                .await?;

        sqlx::query("DELETE FROM topics WHERE id = $1")
            .bind(topic_id)
            .execute(&state.pool)
            .await?;

        for (maybe_url,) in img_urls {
            if let Some(url) = maybe_url {
                delete_stored_image_best_effort(&state, &url).await;
            }
        }
        Ok(Json(json!({ "ok": true, "action": "deleted" })))
    } else {
        sqlx::query("DELETE FROM topic_enrollments WHERE user_id = $1 AND topic_id = $2")
            .bind(auth.id)
            .bind(topic_id)
            .execute(&state.pool)
            .await?;
        Ok(Json(json!({ "ok": true, "action": "unenrolled" })))
    }
}

pub async fn retry_unit(
    State(state): State<AppState>,
    EducatorAiUser(auth): EducatorAiUser,
    Path((topic_id, unit_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Value>, AppError> {
    let enrolled: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM topic_enrollments WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_optional(&state.pool)
    .await?;

    if enrolled.is_none() {
        return Err(AppError::Forbidden("Not enrolled in this topic".to_string()));
    }

    state
        .ai_rate_limiter
        .check_and_record(auth.id, auth.is_admin, AiActionKind::TopicGeneration)
        .await?;

    retry_unit_generation(&state, topic_id, unit_id).await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn generate_level_image(
    State(state): State<AppState>,
    EducatorAiUser(auth): EducatorAiUser,
    Path((topic_id, level_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Value>, AppError> {
    let enrolled: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM topic_enrollments WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_optional(&state.pool)
    .await?;

    if enrolled.is_none() {
        return Err(AppError::Forbidden("Not enrolled in this topic".to_string()));
    }

    state
        .ai_rate_limiter
        .check_and_record(auth.id, auth.is_admin, AiActionKind::ImageGeneration)
        .await?;

    let lvl: LevelRow =
        sqlx::query_as("SELECT * FROM levels WHERE id = $1 AND topic_id = $2")
            .bind(level_id)
            .bind(topic_id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| AppError::NotFound("Level not found".to_string()))?;

    let prompt = lvl
        .image_prompt
        .unwrap_or_else(|| format!("Educational visual diagram explaining: {} — {}", lvl.title, lvl.subtitle));

    sqlx::query("UPDATE levels SET image_status = 'pending', image_prompt = $2 WHERE id = $1")
        .bind(level_id)
        .bind(&prompt)
        .execute(&state.pool)
        .await?;

    let ai = resolve_runtime_ai_config(&state).await?;
    let stored_ref = process_level_image(&state, &ai, level_id, &prompt).await?;
    let (r2_public_base_url,): (Option<String>,) =
        sqlx::query_as("SELECT r2_public_base_url FROM app_settings WHERE id = 1")
            .fetch_one(&state.pool)
            .await?;
    let image_url = resolve_stored_image_url(&stored_ref, r2_public_base_url.as_deref());

    Ok(Json(json!({ "ok": true, "image_url": image_url })))
}

pub async fn update_topic_tags(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
    Json(req): Json<UpdateTopicTagsRequest>,
) -> Result<Json<Value>, AppError> {
    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    if topic.creator_id != auth.id {
        return Err(AppError::Forbidden(
            "Only the topic creator can update tags".to_string(),
        ));
    }

    let mut tx = state.pool.begin().await?;
    let tags = sync_topic_tags_tx(&mut tx, topic_id, &req.tags).await?;
    sqlx::query("UPDATE topics SET updated_at = NOW() WHERE id = $1")
        .bind(topic_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    Ok(Json(json!({ "tags": tags })))
}

pub async fn publish_topic(
    State(state): State<AppState>,
    EducatorUser(auth): EducatorUser,
    Path(topic_id): Path<Uuid>,
    Json(req): Json<PublishTopicRequest>,
) -> Result<Json<Value>, AppError> {
    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    if topic.creator_id != auth.id {
        return Err(AppError::Forbidden(
            "Only the topic creator can publish or unpublish this topic".to_string(),
        ));
    }

    let visibility = match req.visibility.as_deref() {
        Some("private") => "private",
        Some("account") => "account",
        Some("public") => "public",
        Some(_) => {
            return Err(AppError::BadRequest(
                "visibility must be private, account, or public".to_string(),
            ))
        }
        None => {
            if req.is_public.unwrap_or(false) {
                "public"
            } else {
                "private"
            }
        }
    };
    let is_public = visibility == "public";

    let row: (bool, String, Option<chrono::DateTime<chrono::Utc>>) = sqlx::query_as(
        r#"
        UPDATE topics
        SET is_public = $2,
            visibility = $3,
            published_at = CASE WHEN $3 <> 'private' THEN COALESCE(published_at, NOW()) ELSE published_at END,
            updated_at = NOW()
        WHERE id = $1
        RETURNING is_public, visibility, published_at
        "#,
    )
    .bind(topic_id)
    .bind(is_public)
    .bind(visibility)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(json!({
        "is_public": row.0,
        "visibility": row.1,
        "published_at": row.2
    })))
}

pub async fn suggest_topic_edit(
    State(state): State<AppState>,
    EducatorAiUser(auth): EducatorAiUser,
    Path(topic_id): Path<Uuid>,
    Json(req): Json<SuggestTopicImprovementRequest>,
) -> Result<Json<SuggestTopicImprovementResponse>, AppError> {
    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    if topic.creator_id != auth.id {
        return Err(AppError::Forbidden(
            "Only the topic owner can improve this topic".to_string(),
        ));
    }

    state
        .ai_rate_limiter
        .check_and_record(auth.id, auth.is_admin, AiActionKind::TopicImprovement)
        .await?;

    let res = suggest_topic_improvement(&state, &topic, &req).await?;
    Ok(Json(res))
}

pub async fn apply_topic_edit(
    State(state): State<AppState>,
    EducatorAiUser(auth): EducatorAiUser,
    Path(topic_id): Path<Uuid>,
    Json(req): Json<ApplyTopicImprovementRequest>,
) -> Result<Json<ApplyTopicImprovementResponse>, AppError> {
    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    if topic.creator_id != auth.id {
        return Err(AppError::Forbidden(
            "Only the topic owner can apply improvements to this topic".to_string(),
        ));
    }

    let res = apply_topic_improvement(&state, &topic, req.proposal).await?;
    Ok(Json(res))
}
