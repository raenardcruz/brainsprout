use axum::{extract::State, Json};
use axum_extra::extract::{
    cookie::{Cookie, SameSite},
    CookieJar,
};
use chrono::{Duration, Utc};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    crypto::{create_jwt, hash_password, verify_password},
    error::AppError,
    middleware::auth::{AuthUser, AUTH_COOKIE_NAME},
    models::user::{LoginRequest, RegisterRequest, UpdatePreferencesRequest, UserProfile, UserRow},
    services::prompts::normalize_age_band,
    state::AppState,
};

async fn build_user_profile(pool: &PgPool, user: UserRow) -> Result<UserProfile, AppError> {
    let cutoff = Utc::now().date_naive() - Duration::days(6);
    let (weekly_active_days,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM user_activity_days WHERE user_id = $1 AND activity_date >= $2",
    )
    .bind(user.id)
    .bind(cutoff)
    .fetch_one(pool)
    .await
    .unwrap_or((0,));

    let mut profile = UserProfile::from(user);
    profile.weekly_active_days = weekly_active_days as i32;
    Ok(profile)
}

fn build_auth_cookie(token: String) -> Cookie<'static> {
    Cookie::build((AUTH_COOKIE_NAME, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::days(7))
        .build()
}

pub async fn register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<RegisterRequest>,
) -> Result<(CookieJar, Json<UserProfile>), AppError> {
    let username = req.username.trim().to_lowercase();
    let email = req.email.trim().to_lowercase();
    let display_name = req
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&username)
        .to_string();

    if username.len() < 3 || !username.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err(AppError::BadRequest(
            "Username must be at least 3 characters (letters, numbers, _ or -)".to_string(),
        ));
    }
    if !email.contains('@') {
        return Err(AppError::BadRequest("Please provide a valid email address".to_string()));
    }
    if req.password.is_empty() {
        return Err(AppError::BadRequest("Password is required".to_string()));
    }

    let existing: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM users WHERE username = $1 OR email = $2 LIMIT 1")
            .bind(&username)
            .bind(&email)
            .fetch_optional(&state.pool)
            .await?;

    if existing.is_some() {
        return Err(AppError::Conflict(
            "Username or email is already registered".to_string(),
        ));
    }

    // Fallback: if no admin exists (e.g., ADMIN_* env vars omitted), first user becomes admin.
    let admin_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE is_admin = TRUE")
        .fetch_one(&state.pool)
        .await?;
    let is_admin = admin_count.0 == 0;

    if !is_admin && req.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Password must be at least 6 characters".to_string(),
        ));
    }

    let password_hash = hash_password(&req.password)?;
    let user_id = Uuid::new_v4();

    let user: UserRow = sqlx::query_as(
        r#"
        INSERT INTO users (id, username, email, display_name, password_hash, is_admin, ai_approved)
        VALUES ($1, $2, $3, $4, $5, $6, $6)
        RETURNING *
        "#,
    )
    .bind(user_id)
    .bind(&username)
    .bind(&email)
    .bind(&display_name)
    .bind(&password_hash)
    .bind(is_admin)
    .fetch_one(&state.pool)
    .await?;

    let token = create_jwt(user.id, user.is_admin, &state.config.jwt_secret)?;
    let jar = jar.add(build_auth_cookie(token));
    Ok((jar, Json(build_user_profile(&state.pool, user).await?)))
}

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> Result<(CookieJar, Json<UserProfile>), AppError> {
    let ident = req.identifier.trim().to_lowercase();
    if ident.is_empty() || req.password.is_empty() {
        return Err(AppError::BadRequest(
            "Username/email and password are required".to_string(),
        ));
    }

    let user: UserRow =
        sqlx::query_as("SELECT * FROM users WHERE username = $1 OR email = $1 LIMIT 1")
            .bind(&ident)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| AppError::Unauthorized("Invalid credentials".to_string()))?;

    if !verify_password(&req.password, &user.password_hash)? {
        return Err(AppError::Unauthorized("Invalid credentials".to_string()));
    }

    let token = create_jwt(user.id, user.is_admin, &state.config.jwt_secret)?;
    let jar = jar.add(build_auth_cookie(token));
    Ok((jar, Json(build_user_profile(&state.pool, user).await?)))
}

pub async fn logout(jar: CookieJar) -> (CookieJar, Json<Value>) {
    let mut cookie = Cookie::from(AUTH_COOKIE_NAME);
    cookie.set_path("/");
    let jar = jar.remove(cookie);
    (jar, Json(json!({ "ok": true })))
}

pub async fn me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<UserProfile>, AppError> {
    let user: UserRow = sqlx::query_as("SELECT * FROM users WHERE id = $1")
        .bind(auth.id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::Unauthorized("User not found".to_string()))?;

    Ok(Json(build_user_profile(&state.pool, user).await?))
}

pub async fn update_preferences(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<UpdatePreferencesRequest>,
) -> Result<Json<UserProfile>, AppError> {
    let current: UserRow = sqlx::query_as("SELECT * FROM users WHERE id = $1")
        .bind(auth.id)
        .fetch_one(&state.pool)
        .await?;

    let display_name = req
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&current.display_name)
        .to_string();
    let daily_xp_goal = req.daily_xp_goal.unwrap_or(current.daily_xp_goal).clamp(10, 500);
    let sound_enabled = req.sound_enabled.unwrap_or(current.sound_enabled);
    let sound_volume = req.sound_volume.unwrap_or(current.sound_volume).clamp(0.0, 1.0);
    let bgm_enabled = req.bgm_enabled.unwrap_or(current.bgm_enabled);
    let bgm_volume = req.bgm_volume.unwrap_or(current.bgm_volume).clamp(0.0, 1.0);
    let preferred_game_mode = match req.preferred_game_mode.as_deref() {
        Some("island") => "island".to_string(),
        Some("quest") => "quest".to_string(),
        _ => current.preferred_game_mode,
    };
    let learner_age_band = match req.learner_age_band.as_deref() {
        Some(raw) => normalize_age_band(Some(raw)).to_string(),
        None => current.learner_age_band,
    };
    let practice_mode = match req.practice_mode.as_deref() {
        Some("challenge") => "challenge".to_string(),
        Some("cozy") => "cozy".to_string(),
        _ => current.practice_mode,
    };
    let weekly_streak_goal = req
        .weekly_streak_goal
        .unwrap_or(current.weekly_streak_goal)
        .clamp(1, 7);

    let updated: UserRow = sqlx::query_as(
        r#"
        UPDATE users
        SET display_name = $2,
            daily_xp_goal = $3,
            sound_enabled = $4,
            sound_volume = $5,
            bgm_enabled = $6,
            bgm_volume = $7,
            preferred_game_mode = $8,
            learner_age_band = $9,
            practice_mode = $10,
            weekly_streak_goal = $11
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(auth.id)
    .bind(&display_name)
    .bind(daily_xp_goal)
    .bind(sound_enabled)
    .bind(sound_volume)
    .bind(bgm_enabled)
    .bind(bgm_volume)
    .bind(&preferred_game_mode)
    .bind(&learner_age_band)
    .bind(&practice_mode)
    .bind(weekly_streak_goal)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(build_user_profile(&state.pool, updated).await?))
}
