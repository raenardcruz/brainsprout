use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::AdminUser,
    models::user::{AdminUserSummary, UpdateUserApprovalRequest},
    state::AppState,
};

pub async fn list_users(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
) -> Result<Json<Vec<AdminUserSummary>>, AppError> {
    let users: Vec<AdminUserSummary> = sqlx::query_as(
        r#"
        SELECT
            u.id,
            u.account_id,
            u.role,
            u.username,
            u.email,
            u.display_name,
            u.is_admin,
            (u.is_admin OR u.ai_approved) AS ai_approved,
            u.total_xp,
            (SELECT COUNT(*) FROM topics t WHERE t.creator_id = u.id) AS topics_created,
            u.created_at
        FROM users u
        ORDER BY u.is_admin ASC, u.ai_approved ASC, u.created_at DESC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(users))
}

pub async fn update_user_approval(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Path(user_id): Path<Uuid>,
    Json(req): Json<UpdateUserApprovalRequest>,
) -> Result<Json<AdminUserSummary>, AppError> {
    let target: Option<(bool,)> = sqlx::query_as("SELECT is_admin FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await?;

    let (is_admin,) = target.ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    if is_admin && !req.ai_approved {
        return Err(AppError::BadRequest(
            "Admin accounts always have AI generation and chat enabled".to_string(),
        ));
    }

    sqlx::query("UPDATE users SET ai_approved = $2 WHERE id = $1")
        .bind(user_id)
        .bind(req.ai_approved)
        .execute(&state.pool)
        .await?;

    let updated: AdminUserSummary = sqlx::query_as(
        r#"
        SELECT
            u.id,
            u.account_id,
            u.role,
            u.username,
            u.email,
            u.display_name,
            u.is_admin,
            (u.is_admin OR u.ai_approved) AS ai_approved,
            u.total_xp,
            (SELECT COUNT(*) FROM topics t WHERE t.creator_id = u.id) AS topics_created,
            u.created_at
        FROM users u
        WHERE u.id = $1
        "#,
    )
    .bind(user_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(updated))
}
