use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::AuthUser,
    models::topic::{PublicLibraryResponse, PublicTopicDto, TagSummaryDto},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct LibraryQuery {
    pub q: Option<String>,
    pub tag: Option<String>,
    pub difficulty: Option<String>,
    pub scope: Option<String>,
}

pub async fn list_public_library(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<LibraryQuery>,
) -> Result<Json<PublicLibraryResponse>, AppError> {
    if auth.is_student() && auth.student_library_access == "disabled" {
        return Err(AppError::Forbidden(
            "Library access is disabled for students in this account".to_string(),
        ));
    }

    let requested_scope = query
        .scope
        .as_deref()
        .map(str::trim)
        .map(str::to_lowercase)
        .unwrap_or_else(|| "all".to_string());

    let effective_scope = if auth.is_student() && auth.student_library_access == "account_only" {
        "account".to_string()
    } else {
        match requested_scope.as_str() {
            "account" => "account".to_string(),
            "public" => "public".to_string(),
            _ => "all".to_string(),
        }
    };
    let search_q = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));

    let tag_filter = query
        .tag
        .as_deref()
        .map(|s| s.trim().trim_start_matches('#').to_lowercase())
        .filter(|s| !s.is_empty());

    let diff_filter = query
        .difficulty
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty() && s != "all");

    #[derive(sqlx::FromRow)]
    struct Row {
        id: Uuid,
        creator_id: Uuid,
        creator_username: String,
        creator_display_name: String,
        title: String,
        description: String,
        difficulty: String,
        icon_emoji: String,
        accent_color: String,
        learning_goal: String,
        activity_mode: String,
        biome: String,
        document_count: i64,
        generation_status: String,
        total_units: i64,
        ready_units: i64,
        total_levels: i64,
        learners_count: i64,
        tags: Vec<String>,
        already_enrolled: bool,
        visibility: String,
        published_at: Option<chrono::DateTime<chrono::Utc>>,
        created_at: chrono::DateTime<chrono::Utc>,
    }

    let rows: Vec<Row> = sqlx::query_as(
        r#"
        SELECT
            t.id,
            t.creator_id,
            c.username AS creator_username,
            c.display_name AS creator_display_name,
            t.title,
            t.description,
            t.difficulty,
            t.icon_emoji,
            t.accent_color,
            t.learning_goal,
            t.activity_mode,
            t.biome,
            (SELECT COUNT(*) FROM topic_documents d WHERE d.topic_id = t.id) AS document_count,
            t.generation_status,
            (SELECT COUNT(*) FROM units u WHERE u.topic_id = t.id) AS total_units,
            (SELECT COUNT(*) FROM units u WHERE u.topic_id = t.id AND u.generation_status = 'ready') AS ready_units,
            (SELECT COUNT(*) FROM levels l WHERE l.topic_id = t.id) AS total_levels,
            (SELECT COUNT(*) FROM topic_enrollments e2 WHERE e2.topic_id = t.id) AS learners_count,
            ARRAY(
                SELECT tg.name
                FROM topic_tags tt
                JOIN tags tg ON tg.id = tt.tag_id
                WHERE tt.topic_id = t.id
                ORDER BY tg.name ASC
            ) AS tags,
            EXISTS(
                SELECT 1 FROM topic_enrollments e3 WHERE e3.topic_id = t.id AND e3.user_id = $1
            ) AS already_enrolled,
            t.visibility,
            t.published_at,
            t.created_at
        FROM topics t
        JOIN users c ON c.id = t.creator_id
        WHERE (
            ($6 = 'public' AND t.visibility = 'public')
            OR ($6 = 'account' AND t.visibility = 'account' AND t.account_id = $5)
            OR ($6 = 'all' AND (t.visibility = 'public' OR (t.visibility = 'account' AND t.account_id = $5)))
        )
          AND ($2::TEXT IS NULL OR (
              LOWER(t.title) LIKE $2
              OR LOWER(t.description) LIKE $2
              OR EXISTS (
                  SELECT 1 FROM topic_tags tt2
                  JOIN tags tg2 ON tg2.id = tt2.tag_id
                  WHERE tt2.topic_id = t.id AND LOWER(tg2.name) LIKE $2
              )
          ))
          AND ($3::TEXT IS NULL OR EXISTS (
              SELECT 1 FROM topic_tags tt3
              JOIN tags tg3 ON tg3.id = tt3.tag_id
              WHERE tt3.topic_id = t.id AND tg3.name = $3
          ))
          AND ($4::TEXT IS NULL OR LOWER(t.difficulty) = $4)
        ORDER BY t.published_at DESC NULLS LAST, t.created_at DESC
        LIMIT 100
        "#,
    )
    .bind(auth.id)
    .bind(&search_q)
    .bind(&tag_filter)
    .bind(&diff_filter)
    .bind(auth.account_id)
    .bind(&effective_scope)
    .fetch_all(&state.pool)
    .await?;

    let available_tags: Vec<TagSummaryDto> = sqlx::query_as(
        r#"
        SELECT tg.name, COUNT(DISTINCT tt.topic_id) AS topic_count
        FROM tags tg
        JOIN topic_tags tt ON tt.tag_id = tg.id
        JOIN topics t ON t.id = tt.topic_id
        WHERE (
            ($2 = 'public' AND t.visibility = 'public')
            OR ($2 = 'account' AND t.visibility = 'account' AND t.account_id = $1)
            OR ($2 = 'all' AND (t.visibility = 'public' OR (t.visibility = 'account' AND t.account_id = $1)))
        )
        GROUP BY tg.id, tg.name
        ORDER BY topic_count DESC, tg.name ASC
        LIMIT 50
        "#,
    )
    .bind(auth.account_id)
    .bind(&effective_scope)
    .fetch_all(&state.pool)
    .await?;

    let topics = rows
        .into_iter()
        .map(|r| PublicTopicDto {
            id: r.id,
            creator_id: r.creator_id,
            creator_username: r.creator_username,
            creator_display_name: r.creator_display_name,
            title: r.title,
            description: r.description,
            difficulty: r.difficulty,
            icon_emoji: r.icon_emoji,
            accent_color: r.accent_color,
            learning_goal: r.learning_goal,
            activity_mode: r.activity_mode,
            biome: r.biome,
            document_count: r.document_count,
            generation_status: r.generation_status,
            total_units: r.total_units,
            ready_units: r.ready_units,
            total_levels: r.total_levels,
            learners_count: r.learners_count,
            tags: r.tags,
            already_enrolled: r.already_enrolled,
            visibility: r.visibility,
            published_at: r.published_at,
            created_at: r.created_at,
        })
        .collect();

    Ok(Json(PublicLibraryResponse {
        topics,
        available_tags,
    }))
}

pub async fn enroll_public_topic(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    if auth.is_student() && auth.student_library_access == "disabled" {
        return Err(AppError::Forbidden(
            "Library access is disabled for students in this account".to_string(),
        ));
    }

    let topic: Option<(Uuid, Uuid, String, String)> =
        sqlx::query_as("SELECT id, account_id, visibility, biome FROM topics WHERE id = $1")
            .bind(topic_id)
            .fetch_optional(&state.pool)
            .await?;

    let (_, topic_account_id, visibility, biome) =
        topic.ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    let allowed = match visibility.as_str() {
        "public" => !auth.is_student() || auth.student_library_access == "account_and_public",
        "account" => topic_account_id == auth.account_id,
        _ => false,
    };

    if !allowed {
        return Err(AppError::Forbidden(
            "This topic is not available in your library".to_string(),
        ));
    }

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        r#"
        INSERT INTO topic_enrollments (id, user_id, topic_id, role)
        VALUES ($1, $2, $3, 'shared')
        ON CONFLICT (user_id, topic_id) DO NOTHING
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(auth.id)
    .bind(topic_id)
    .execute(&mut *tx)
    .await?;

    crate::services::island_layout::ensure_user_island_initialized(&mut tx, auth.id, topic_id, &biome)
        .await?;
    tx.commit().await?;

    Ok(Json(json!({ "ok": true, "topic_id": topic_id })))
}
