use axum::{
    extract::{Path, State},
    Json,
};
use rand::{distributions::Alphanumeric, Rng};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::{AuthUser, EducatorUser},
    models::{
        share::{
            AssignTopicRequest, AssignTopicResponse, CreateDirectShareRequest, PendingShareInvite,
            SharePreviewDto, ToggleShareLinkRequest, TopicShareEntry, TopicSharesResponse,
        },
        topic::TopicRow,
    },
    state::AppState,
};

fn random_share_code() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(10)
        .map(char::from)
        .collect::<String>()
        .to_uppercase()
}

pub async fn get_topic_shares(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
) -> Result<Json<TopicSharesResponse>, AppError> {
    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    if topic.creator_id != auth.id {
        return Err(AppError::Forbidden(
            "Only the topic creator can manage sharing settings".to_string(),
        ));
    }

    let direct_shares: Vec<TopicShareEntry> = sqlx::query_as(
        r#"
        SELECT s.id, s.topic_id, s.shared_with_user_id,
               u.username AS shared_with_username,
               u.display_name AS shared_with_display_name,
               s.status, s.created_at
        FROM topic_shares s
        JOIN users u ON u.id = s.shared_with_user_id
        WHERE s.topic_id = $1
        ORDER BY s.created_at DESC
        "#,
    )
    .bind(topic_id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(TopicSharesResponse {
        share_code: topic.share_code,
        share_link_enabled: topic.share_link_enabled,
        direct_shares,
    }))
}

pub async fn create_direct_share(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
    Json(req): Json<CreateDirectShareRequest>,
) -> Result<Json<TopicShareEntry>, AppError> {
    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    if topic.creator_id != auth.id {
        return Err(AppError::Forbidden(
            "Only the topic creator can share this topic".to_string(),
        ));
    }

    let ident = req.identifier.trim().to_lowercase();
    if ident.is_empty() {
        return Err(AppError::BadRequest(
            "Enter a username or email to share with".to_string(),
        ));
    }

    let target: Option<(Uuid, String, String)> = sqlx::query_as(
        "SELECT id, username, display_name FROM users WHERE username = $1 OR email = $1 LIMIT 1",
    )
    .bind(&ident)
    .fetch_optional(&state.pool)
    .await?;

    let (target_id, target_username, target_display) = target
        .ok_or_else(|| AppError::NotFound("No BrainSprout user matches that username or email".to_string()))?;

    if topic.visibility != "public" {
        let same_account: Option<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM account_memberships WHERE user_id = $1 AND account_id = $2",
        )
        .bind(target_id)
        .bind(topic.account_id)
        .fetch_optional(&state.pool)
        .await?;
        if same_account.is_none() {
            return Err(AppError::Forbidden(
                "You can only share non-public topics with members of the same account".to_string(),
            ));
        }
    }

    if target_id == auth.id {
        return Err(AppError::BadRequest(
            "You already own this topic".to_string(),
        ));
    }

    let share_id = Uuid::new_v4();
    let created_row: (Uuid, String, chrono::DateTime<chrono::Utc>) = sqlx::query_as(
        r#"
        INSERT INTO topic_shares (id, topic_id, shared_by_user_id, shared_with_user_id, status)
        VALUES ($1, $2, $3, $4, 'pending')
        ON CONFLICT (topic_id, shared_with_user_id)
        DO UPDATE SET shared_by_user_id = EXCLUDED.shared_by_user_id
        RETURNING id, status, created_at
        "#,
    )
    .bind(share_id)
    .bind(topic_id)
    .bind(auth.id)
    .bind(target_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(TopicShareEntry {
        id: created_row.0,
        topic_id,
        shared_with_user_id: target_id,
        shared_with_username: target_username,
        shared_with_display_name: target_display,
        status: created_row.1,
        created_at: created_row.2,
    }))
}

pub async fn revoke_direct_share(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, share_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Value>, AppError> {
    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    if topic.creator_id != auth.id {
        return Err(AppError::Forbidden("Forbidden".to_string()));
    }

    sqlx::query("DELETE FROM topic_shares WHERE id = $1 AND topic_id = $2")
        .bind(share_id)
        .bind(topic_id)
        .execute(&state.pool)
        .await?;

    Ok(Json(json!({ "ok": true })))
}

pub async fn toggle_share_link(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
    Json(req): Json<ToggleShareLinkRequest>,
) -> Result<Json<Value>, AppError> {
    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    if topic.creator_id != auth.id {
        return Err(AppError::Forbidden(
            "Only the creator can update the share link".to_string(),
        ));
    }

    let next_code = if req.regenerate == Some(true) {
        random_share_code()
    } else {
        topic.share_code
    };

    sqlx::query(
        "UPDATE topics SET share_link_enabled = $2, share_code = $3, updated_at = NOW() WHERE id = $1",
    )
    .bind(topic_id)
    .bind(req.enabled)
    .bind(&next_code)
    .execute(&state.pool)
    .await?;

    Ok(Json(json!({
        "share_code": next_code,
        "share_link_enabled": req.enabled
    })))
}

pub async fn list_pending_invites(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<PendingShareInvite>>, AppError> {
    let invites: Vec<PendingShareInvite> = sqlx::query_as(
        r#"
        SELECT s.id AS share_id,
               t.id AS topic_id,
               t.title AS topic_title,
               t.description AS topic_description,
               t.icon_emoji,
               t.difficulty,
               u.username AS shared_by_username,
               u.display_name AS shared_by_display_name,
               s.created_at
        FROM topic_shares s
        JOIN topics t ON t.id = s.topic_id
        JOIN users u ON u.id = s.shared_by_user_id
        WHERE s.shared_with_user_id = $1 AND s.status = 'pending'
        ORDER BY s.created_at DESC
        "#,
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(invites))
}

pub async fn accept_direct_share(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(share_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let share: Option<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, topic_id FROM topic_shares WHERE id = $1 AND shared_with_user_id = $2",
    )
    .bind(share_id)
    .bind(auth.id)
    .fetch_optional(&state.pool)
    .await?;

    let (_, topic_id) =
        share.ok_or_else(|| AppError::NotFound("Share invitation not found".to_string()))?;

    let mut tx = state.pool.begin().await?;
    sqlx::query("UPDATE topic_shares SET status = 'accepted' WHERE id = $1")
        .bind(share_id)
        .execute(&mut *tx)
        .await?;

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

    let topic_biome: String = sqlx::query_scalar("SELECT biome FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&mut *tx)
        .await?
        .unwrap_or_else(|| "meadow".to_string());

    crate::services::island_layout::ensure_user_island_initialized(
        &mut tx,
        auth.id,
        topic_id,
        &topic_biome,
    )
    .await?;

    tx.commit().await?;

    Ok(Json(json!({ "ok": true, "topic_id": topic_id })))
}

pub async fn preview_share_code(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(code): Path<String>,
) -> Result<Json<SharePreviewDto>, AppError> {
    let clean_code = code.trim().to_uppercase();

    #[derive(sqlx::FromRow)]
    struct Row {
        id: Uuid,
        account_id: Uuid,
        visibility: String,
        title: String,
        description: String,
        difficulty: String,
        icon_emoji: String,
        accent_color: String,
        share_link_enabled: bool,
        creator_username: String,
        creator_display_name: String,
        total_units: i64,
        total_levels: i64,
    }

    let row: Row = sqlx::query_as(
        r#"
        SELECT t.id, t.account_id, t.visibility, t.title, t.description, t.difficulty, t.icon_emoji, t.accent_color,
               t.share_link_enabled,
               u.username AS creator_username,
               u.display_name AS creator_display_name,
               (SELECT COUNT(*) FROM units un WHERE un.topic_id = t.id) AS total_units,
               (SELECT COUNT(*) FROM levels lv WHERE lv.topic_id = t.id) AS total_levels
        FROM topics t
        JOIN users u ON u.id = t.creator_id
        WHERE t.share_code = $1
        "#,
    )
    .bind(&clean_code)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Share link not found".to_string()))?;

    if !row.share_link_enabled {
        return Err(AppError::Forbidden(
            "This share link is currently disabled by its creator".to_string(),
        ));
    }

    if row.visibility != "public" && row.account_id != auth.account_id {
        return Err(AppError::Forbidden(
            "This topic belongs to another account and is not publicly shared".to_string(),
        ));
    }

    let enrolled: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM topic_enrollments WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(auth.id)
    .bind(row.id)
    .fetch_optional(&state.pool)
    .await?;

    Ok(Json(SharePreviewDto {
        topic_id: row.id,
        title: row.title,
        description: row.description,
        difficulty: row.difficulty,
        icon_emoji: row.icon_emoji,
        accent_color: row.accent_color,
        creator_username: row.creator_username,
        creator_display_name: row.creator_display_name,
        total_units: row.total_units,
        total_levels: row.total_levels,
        already_enrolled: enrolled.is_some(),
    }))
}

pub async fn enroll_via_share_code(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(code): Path<String>,
) -> Result<Json<Value>, AppError> {
    let clean_code = code.trim().to_uppercase();
    let topic: Option<(Uuid, Uuid, String, bool, String)> =
        sqlx::query_as("SELECT id, account_id, visibility, share_link_enabled, biome FROM topics WHERE share_code = $1")
            .bind(&clean_code)
            .fetch_optional(&state.pool)
            .await?;

    let (topic_id, topic_account_id, visibility, enabled, biome) =
        topic.ok_or_else(|| AppError::NotFound("Invalid share code".to_string()))?;
    if !enabled {
        return Err(AppError::Forbidden(
            "This share link is disabled by its creator".to_string(),
        ));
    }
    if visibility != "public" && topic_account_id != auth.account_id {
        return Err(AppError::Forbidden(
            "This topic belongs to another account and is not publicly shared".to_string(),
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

pub async fn assign_topic_to_students(
    State(state): State<AppState>,
    EducatorUser(auth): EducatorUser,
    Path(topic_id): Path<Uuid>,
    Json(req): Json<AssignTopicRequest>,
) -> Result<Json<AssignTopicResponse>, AppError> {
    if req.student_ids.is_empty() {
        return Err(AppError::BadRequest(
            "Select at least one student to assign this lesson".to_string(),
        ));
    }

    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    if topic.visibility != "public" && topic.account_id != auth.account_id && !auth.is_admin {
        return Err(AppError::Forbidden(
            "You can only assign topics from your own account or the public library".to_string(),
        ));
    }

    let mut tx = state.pool.begin().await?;
    let mut assigned_count = 0usize;

    for student_id in &req.student_ids {
        let valid_student: Option<(Uuid,)> = sqlx::query_as(
            "SELECT user_id FROM account_memberships WHERE user_id = $1 AND account_id = $2 AND role = 'student'",
        )
        .bind(student_id)
        .bind(auth.account_id)
        .fetch_optional(&mut *tx)
        .await?;

        if valid_student.is_none() {
            return Err(AppError::Forbidden(
                "All assigned users must be students in your account".to_string(),
            ));
        }

        if auth.role == "parent" && !auth.is_admin {
            let linked: Option<(Uuid,)> = sqlx::query_as(
                "SELECT id FROM parent_student_links WHERE account_id = $1 AND parent_id = $2 AND student_id = $3",
            )
            .bind(auth.account_id)
            .bind(auth.id)
            .bind(student_id)
            .fetch_optional(&mut *tx)
            .await?;

            if linked.is_none() {
                return Err(AppError::Forbidden(
                    "Parents can only assign lessons to their linked children".to_string(),
                ));
            }
        }

        sqlx::query(
            r#"
            INSERT INTO topic_enrollments (id, user_id, topic_id, role, assigned_by_user_id)
            VALUES ($1, $2, $3, 'assigned', $4)
            ON CONFLICT (user_id, topic_id)
            DO UPDATE SET role = CASE WHEN topic_enrollments.role = 'owner' THEN 'owner' ELSE 'assigned' END,
                          assigned_by_user_id = EXCLUDED.assigned_by_user_id
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(student_id)
        .bind(topic_id)
        .bind(auth.id)
        .execute(&mut *tx)
        .await?;

        crate::services::island_layout::ensure_user_island_initialized(
            &mut tx,
            *student_id,
            topic_id,
            &topic.biome,
        )
        .await?;
        assigned_count += 1;
    }

    tx.commit().await?;

    Ok(Json(AssignTopicResponse { assigned_count }))
}
