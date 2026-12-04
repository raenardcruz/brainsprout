use axum::{
    extract::{Path, State},
    Json,
};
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
    models::{
        account::{AccountRow, InvitePreviewDto},
        user::{
            AccountMembershipDto, JoinInviteRequest, LoginRequest, RegisterRequest,
            SwitchAccountRequest, UpdatePreferencesRequest, UserProfile, UserRow,
        },
    },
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

    let account: AccountRow = sqlx::query_as("SELECT * FROM accounts WHERE id = $1")
        .bind(user.account_id)
        .fetch_one(pool)
        .await?;

    let accounts: Vec<AccountMembershipDto> = sqlx::query_as(
        r#"
        SELECT
            m.account_id,
            a.name AS account_name,
            m.role,
            m.ai_approved,
            a.ai_enabled AS account_ai_enabled,
            a.invites_enabled AS account_invites_enabled,
            a.allowed_game_mode,
            a.student_library_access
        FROM account_memberships m
        JOIN accounts a ON a.id = m.account_id
        WHERE m.user_id = $1
        ORDER BY m.created_at ASC
        "#,
    )
    .bind(user.id)
    .fetch_all(pool)
    .await?;

    let mut profile = UserProfile::from(user);
    profile.weekly_active_days = weekly_active_days as i32;
    profile.account_name = account.name;
    profile.account_ai_enabled = account.ai_enabled;
    profile.account_invites_enabled = account.invites_enabled;
    profile.allowed_game_mode = account.allowed_game_mode;
    profile.student_library_access = account.student_library_access;
    profile.accounts = accounts;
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

    let existing_by_email: Option<UserRow> =
        sqlx::query_as("SELECT * FROM users WHERE email = $1 LIMIT 1")
            .bind(&email)
            .fetch_optional(&state.pool)
            .await?;

    if let Some(ref existing_user) = existing_by_email {
        if !verify_password(&req.password, &existing_user.password_hash)? {
            return Err(AppError::Conflict(
                "This email is already registered. Enter its existing password to add another account to it.".to_string(),
            ));
        }
    } else {
        let existing_username: Option<(Uuid,)> =
            sqlx::query_as("SELECT id FROM users WHERE username = $1 LIMIT 1")
                .bind(&username)
                .fetch_optional(&state.pool)
                .await?;
        if existing_username.is_some() {
            return Err(AppError::Conflict(
                "Username is already taken".to_string(),
            ));
        }
    }

    // Fallback: if no admin exists (e.g., ADMIN_* env vars omitted), first user becomes admin.
    let admin_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE is_admin = TRUE")
        .fetch_one(&state.pool)
        .await?;
    let is_admin = existing_by_email.is_none() && admin_count.0 == 0;

    if existing_by_email.is_none() && !is_admin && req.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Password must be at least 6 characters".to_string(),
        ));
    }

    let password_hash = hash_password(&req.password)?;
    let user_id = existing_by_email.as_ref().map(|u| u.id).unwrap_or_else(Uuid::new_v4);
    let mode = req
        .mode
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if req.invite_code.as_deref().is_some_and(|s| !s.trim().is_empty()) {
                "join_account"
            } else {
                "create_account"
            }
        });

    let mut tx = state.pool.begin().await?;

    let (target_account_id, target_role, target_ai_approved) = if mode == "join_account" {
        let code = req
            .invite_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::BadRequest("Invite code is required to join an account".to_string()))?
            .to_uppercase();

        #[derive(sqlx::FromRow)]
        struct InviteRow {
            id: Uuid,
            account_id: Uuid,
            role: String,
            max_uses: Option<i32>,
            uses_count: i32,
            expires_at: Option<chrono::DateTime<Utc>>,
            invites_enabled: bool,
        }

        let invite: InviteRow = sqlx::query_as(
            r#"
            SELECT i.id, i.account_id, i.role, i.max_uses, i.uses_count, i.expires_at, a.invites_enabled
            FROM account_invites i
            JOIN accounts a ON a.id = i.account_id
            WHERE UPPER(i.code) = $1
            FOR UPDATE OF i
            "#,
        )
        .bind(&code)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Invite code not found".to_string()))?;

        if !invite.invites_enabled {
            return Err(AppError::Forbidden(
                "This account is not yet enabled for member invites by the Super Admin".to_string(),
            ));
        }
        if let Some(exp) = invite.expires_at {
            if exp < Utc::now() {
                return Err(AppError::BadRequest("This invite code has expired".to_string()));
            }
        }
        if let Some(max) = invite.max_uses {
            if invite.uses_count >= max {
                return Err(AppError::BadRequest(
                    "This invite code has reached its maximum uses".to_string(),
                ));
            }
        }

        if existing_by_email.is_some() {
            let already_member: Option<(Uuid,)> = sqlx::query_as(
                "SELECT id FROM account_memberships WHERE user_id = $1 AND account_id = $2",
            )
            .bind(user_id)
            .bind(invite.account_id)
            .fetch_optional(&mut *tx)
            .await?;
            if already_member.is_some() {
                return Err(AppError::Conflict(
                    "Your email is already a member of this account".to_string(),
                ));
            }
        }

        sqlx::query("UPDATE account_invites SET uses_count = uses_count + 1 WHERE id = $1")
            .bind(invite.id)
            .execute(&mut *tx)
            .await?;

        (invite.account_id, invite.role, true)
    } else {
        let account_name = req
            .account_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(|| format!("{display_name}'s Account"));

        let account_id = Uuid::new_v4();
        // Newly registered accounts start pending Super-Admin approval unless this is the initial platform super-admin.
        let account_enabled = is_admin;

        sqlx::query(
            r#"
            INSERT INTO accounts (id, name, ai_enabled, invites_enabled, allowed_game_mode, student_library_access)
            VALUES ($1, $2, $3, $3, 'both', 'account_and_public')
            "#,
        )
        .bind(account_id)
        .bind(&account_name)
        .bind(account_enabled)
        .execute(&mut *tx)
        .await?;

        (account_id, "admin".to_string(), is_admin)
    };

    let user: UserRow = if existing_by_email.is_some() {
        sqlx::query(
            r#"
            INSERT INTO account_memberships (id, user_id, account_id, role, ai_approved)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(target_account_id)
        .bind(&target_role)
        .bind(target_ai_approved)
        .execute(&mut *tx)
        .await?;

        sqlx::query_as(
            r#"
            UPDATE users
            SET account_id = $2, role = $3, ai_approved = $4
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(target_account_id)
        .bind(&target_role)
        .bind(target_ai_approved)
        .fetch_one(&mut *tx)
        .await?
    } else {
        let created: UserRow = sqlx::query_as(
            r#"
            INSERT INTO users (id, account_id, role, username, email, display_name, password_hash, is_admin, ai_approved)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(target_account_id)
        .bind(&target_role)
        .bind(&username)
        .bind(&email)
        .bind(&display_name)
        .bind(&password_hash)
        .bind(is_admin)
        .bind(target_ai_approved)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO account_memberships (id, user_id, account_id, role, ai_approved)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(target_account_id)
        .bind(&target_role)
        .bind(target_ai_approved)
        .execute(&mut *tx)
        .await?;

        created
    };

    tx.commit().await?;

    let token = create_jwt(user.id, user.is_admin, &state.config.jwt_secret)?;
    let jar = jar.add(build_auth_cookie(token));
    Ok((jar, Json(build_user_profile(&state.pool, user).await?)))
}

pub async fn preview_invite(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Json<InvitePreviewDto>, AppError> {
    let normalized = code.trim().to_uppercase();

    #[derive(sqlx::FromRow)]
    struct Row {
        code: String,
        account_id: Uuid,
        account_name: String,
        role: String,
        max_uses: Option<i32>,
        uses_count: i32,
        expires_at: Option<chrono::DateTime<Utc>>,
        invites_enabled: bool,
    }

    let row: Row = sqlx::query_as(
        r#"
        SELECT i.code, i.account_id, a.name AS account_name, i.role, i.max_uses, i.uses_count, i.expires_at, a.invites_enabled
        FROM account_invites i
        JOIN accounts a ON a.id = i.account_id
        WHERE UPPER(i.code) = $1
        "#,
    )
    .bind(&normalized)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Invite code not found".to_string()))?;

    let mut valid = true;
    let mut reason = None;

    if !row.invites_enabled {
        valid = false;
        reason = Some("Account invites are currently disabled by Super Admin".to_string());
    } else if row.expires_at.is_some_and(|e| e < Utc::now()) {
        valid = false;
        reason = Some("Invite code has expired".to_string());
    } else if row.max_uses.is_some_and(|m| row.uses_count >= m) {
        valid = false;
        reason = Some("Invite code has reached maximum uses".to_string());
    }

    Ok(Json(InvitePreviewDto {
        code: row.code,
        account_id: row.account_id,
        account_name: row.account_name,
        role: row.role,
        valid,
        reason,
    }))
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

pub async fn switch_account(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<SwitchAccountRequest>,
) -> Result<Json<UserProfile>, AppError> {
    let membership: Option<(String, bool)> = sqlx::query_as(
        "SELECT role, ai_approved FROM account_memberships WHERE user_id = $1 AND account_id = $2",
    )
    .bind(auth.id)
    .bind(req.account_id)
    .fetch_optional(&state.pool)
    .await?;

    let (role, ai_approved) = membership.ok_or_else(|| {
        AppError::Forbidden("You are not a member of the selected account".to_string())
    })?;

    let updated: UserRow = sqlx::query_as(
        r#"
        UPDATE users
        SET account_id = $2,
            role = $3,
            ai_approved = $4
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(auth.id)
    .bind(req.account_id)
    .bind(&role)
    .bind(ai_approved)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(build_user_profile(&state.pool, updated).await?))
}

pub async fn join_invite_authenticated(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<JoinInviteRequest>,
) -> Result<Json<UserProfile>, AppError> {
    let code = req.invite_code.trim().to_uppercase();
    if code.is_empty() {
        return Err(AppError::BadRequest("Invite code is required".to_string()));
    }

    #[derive(sqlx::FromRow)]
    struct InviteRow {
        id: Uuid,
        account_id: Uuid,
        role: String,
        max_uses: Option<i32>,
        uses_count: i32,
        expires_at: Option<chrono::DateTime<Utc>>,
        invites_enabled: bool,
    }

    let mut tx = state.pool.begin().await?;

    let invite: InviteRow = sqlx::query_as(
        r#"
        SELECT i.id, i.account_id, i.role, i.max_uses, i.uses_count, i.expires_at, a.invites_enabled
        FROM account_invites i
        JOIN accounts a ON a.id = i.account_id
        WHERE UPPER(i.code) = $1
        FOR UPDATE OF i
        "#,
    )
    .bind(&code)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Invite code not found".to_string()))?;

    if !invite.invites_enabled {
        return Err(AppError::Forbidden(
            "This account is not yet enabled for member invites by the Super Admin".to_string(),
        ));
    }
    if invite.expires_at.is_some_and(|e| e < Utc::now()) {
        return Err(AppError::BadRequest("This invite code has expired".to_string()));
    }
    if invite.max_uses.is_some_and(|m| invite.uses_count >= m) {
        return Err(AppError::BadRequest(
            "This invite code has reached its maximum uses".to_string(),
        ));
    }

    let existing: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM account_memberships WHERE user_id = $1 AND account_id = $2",
    )
    .bind(auth.id)
    .bind(invite.account_id)
    .fetch_optional(&mut *tx)
    .await?;

    if existing.is_none() {
        sqlx::query("UPDATE account_invites SET uses_count = uses_count + 1 WHERE id = $1")
            .bind(invite.id)
            .execute(&mut *tx)
            .await?;

        sqlx::query(
            r#"
            INSERT INTO account_memberships (id, user_id, account_id, role, ai_approved)
            VALUES ($1, $2, $3, $4, TRUE)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(auth.id)
        .bind(invite.account_id)
        .bind(&invite.role)
        .execute(&mut *tx)
        .await?;
    }

    let updated: UserRow = sqlx::query_as(
        r#"
        UPDATE users
        SET account_id = $2,
            role = $3,
            ai_approved = TRUE
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(auth.id)
    .bind(invite.account_id)
    .bind(&invite.role)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(build_user_profile(&state.pool, updated).await?))
}
