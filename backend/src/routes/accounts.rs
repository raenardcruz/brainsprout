use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{Duration, Utc};
use rand::{distributions::Alphanumeric, Rng};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    crypto::hash_password,
    error::AppError,
    middleware::auth::{AccountAdminUser, AdminUser, EducatorUser},
    models::{
        account::{
            AccountInviteDto, AccountRow, AdminAccountSummary, AdminUpdateAccountRequest,
            CreateInviteRequest, CreateMemberRequest, CreateParentStudentLinkRequest,
            ParentStudentLinkDto, StudentSummaryDto, UpdateAccountSettingsRequest,
            UpdateMemberRequest,
        },
        user::AdminUserSummary,
    },
    state::AppState,
};

fn normalize_role(raw: &str) -> Result<String, AppError> {
    match raw.trim().to_lowercase().as_str() {
        "admin" => Ok("admin".to_string()),
        "teacher" => Ok("teacher".to_string()),
        "parent" => Ok("parent".to_string()),
        "student" => Ok("student".to_string()),
        _ => Err(AppError::BadRequest(
            "Role must be one of: admin, teacher, parent, student".to_string(),
        )),
    }
}

fn normalize_game_mode(raw: &str) -> Result<String, AppError> {
    match raw.trim().to_lowercase().as_str() {
        "quest_path" => Ok("quest_path".to_string()),
        "island_mode" => Ok("island_mode".to_string()),
        "both" => Ok("both".to_string()),
        _ => Err(AppError::BadRequest(
            "allowed_game_mode must be quest_path, island_mode, or both".to_string(),
        )),
    }
}

fn normalize_library_access(raw: &str) -> Result<String, AppError> {
    match raw.trim().to_lowercase().as_str() {
        "disabled" => Ok("disabled".to_string()),
        "account_only" => Ok("account_only".to_string()),
        "account_and_public" => Ok("account_and_public".to_string()),
        _ => Err(AppError::BadRequest(
            "student_library_access must be disabled, account_only, or account_and_public"
                .to_string(),
        )),
    }
}

fn random_invite_code() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(8)
        .map(char::from)
        .collect::<String>()
        .to_uppercase()
}

pub async fn get_my_account(
    State(state): State<AppState>,
    AccountAdminUser(auth): AccountAdminUser,
) -> Result<Json<AccountRow>, AppError> {
    let account: AccountRow = sqlx::query_as("SELECT * FROM accounts WHERE id = $1")
        .bind(auth.account_id)
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(account))
}

pub async fn update_my_account_settings(
    State(state): State<AppState>,
    AccountAdminUser(auth): AccountAdminUser,
    Json(req): Json<UpdateAccountSettingsRequest>,
) -> Result<Json<AccountRow>, AppError> {
    let current: AccountRow = sqlx::query_as("SELECT * FROM accounts WHERE id = $1")
        .bind(auth.account_id)
        .fetch_one(&state.pool)
        .await?;

    let name = req
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or(current.name);

    let allowed_game_mode = match req.allowed_game_mode.as_deref() {
        Some(v) => normalize_game_mode(v)?,
        None => current.allowed_game_mode,
    };

    let student_library_access = match req.student_library_access.as_deref() {
        Some(v) => normalize_library_access(v)?,
        None => current.student_library_access,
    };

    let updated: AccountRow = sqlx::query_as(
        r#"
        UPDATE accounts
        SET name = $2,
            allowed_game_mode = $3,
            student_library_access = $4,
            updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(auth.account_id)
    .bind(&name)
    .bind(&allowed_game_mode)
    .bind(&student_library_access)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(updated))
}

pub async fn list_account_members(
    State(state): State<AppState>,
    AccountAdminUser(auth): AccountAdminUser,
) -> Result<Json<Vec<AdminUserSummary>>, AppError> {
    let members = fetch_account_members(&state.pool, auth.account_id).await?;
    Ok(Json(members))
}

async fn fetch_account_members(
    pool: &sqlx::PgPool,
    account_id: Uuid,
) -> Result<Vec<AdminUserSummary>, AppError> {
    let rows: Vec<AdminUserSummary> = sqlx::query_as(
        r#"
        SELECT
            u.id,
            m.account_id,
            m.role,
            u.username,
            u.email,
            u.display_name,
            u.is_admin,
            (u.is_admin OR m.ai_approved) AS ai_approved,
            u.total_xp,
            (SELECT COUNT(*) FROM topics t WHERE t.creator_id = u.id AND t.account_id = m.account_id) AS topics_created,
            m.created_at
        FROM account_memberships m
        JOIN users u ON u.id = m.user_id
        WHERE m.account_id = $1
        ORDER BY
            CASE m.role WHEN 'admin' THEN 0 WHEN 'teacher' THEN 1 WHEN 'parent' THEN 2 ELSE 3 END,
            m.created_at DESC
        "#,
    )
    .bind(account_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn create_account_member(
    State(state): State<AppState>,
    AccountAdminUser(auth): AccountAdminUser,
    Json(req): Json<CreateMemberRequest>,
) -> Result<Json<AdminUserSummary>, AppError> {
    if !auth.is_admin && !auth.account_invites_enabled {
        return Err(AppError::Forbidden(
            "Super-admin approval is required before this account can add or invite members"
                .to_string(),
        ));
    }

    let role = normalize_role(&req.role)?;
    let username = req.username.trim().to_lowercase();
    let email = req.email.trim().to_lowercase();
    let display_name = req
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&username)
        .to_string();

    if username.len() < 3
        || !username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(AppError::BadRequest(
            "Username must be at least 3 characters (letters, numbers, _ or -)".to_string(),
        ));
    }
    if !email.contains('@') {
        return Err(AppError::BadRequest(
            "Please provide a valid email address".to_string(),
        ));
    }
    if req.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Password must be at least 6 characters".to_string(),
        ));
    }

    let existing_by_email: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM users WHERE email = $1 LIMIT 1")
            .bind(&email)
            .fetch_optional(&state.pool)
            .await?;

    let ai_approved = req.ai_approved.unwrap_or(true);

    let user_id = if let Some((existing_uid,)) = existing_by_email {
        let already_in_account: Option<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM account_memberships WHERE user_id = $1 AND account_id = $2",
        )
        .bind(existing_uid)
        .bind(auth.account_id)
        .fetch_optional(&state.pool)
        .await?;

        if already_in_account.is_some() {
            return Err(AppError::Conflict(
                "This email is already a member of this account".to_string(),
            ));
        }

        sqlx::query(
            r#"
            INSERT INTO account_memberships (id, user_id, account_id, role, ai_approved)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(existing_uid)
        .bind(auth.account_id)
        .bind(&role)
        .bind(ai_approved)
        .execute(&state.pool)
        .await?;

        existing_uid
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

        let pw_hash = hash_password(&req.password)?;
        let new_uid = Uuid::new_v4();

        let mut tx = state.pool.begin().await?;
        sqlx::query(
            r#"
            INSERT INTO users (id, account_id, role, username, email, display_name, password_hash, is_admin, ai_approved)
            VALUES ($1, $2, $3, $4, $5, $6, $7, FALSE, $8)
            "#,
        )
        .bind(new_uid)
        .bind(auth.account_id)
        .bind(&role)
        .bind(&username)
        .bind(&email)
        .bind(&display_name)
        .bind(&pw_hash)
        .bind(ai_approved)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO account_memberships (id, user_id, account_id, role, ai_approved)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(new_uid)
        .bind(auth.account_id)
        .bind(&role)
        .bind(ai_approved)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        new_uid
    };

    let member: AdminUserSummary = sqlx::query_as(
        r#"
        SELECT
            u.id,
            m.account_id,
            m.role,
            u.username,
            u.email,
            u.display_name,
            u.is_admin,
            (u.is_admin OR m.ai_approved) AS ai_approved,
            u.total_xp,
            (SELECT COUNT(*) FROM topics t WHERE t.creator_id = u.id AND t.account_id = m.account_id) AS topics_created,
            m.created_at
        FROM account_memberships m
        JOIN users u ON u.id = m.user_id
        WHERE m.user_id = $1 AND m.account_id = $2
        "#,
    )
    .bind(user_id)
    .bind(auth.account_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(member))
}

pub async fn update_account_member(
    State(state): State<AppState>,
    AccountAdminUser(auth): AccountAdminUser,
    Path(member_id): Path<Uuid>,
    Json(req): Json<UpdateMemberRequest>,
) -> Result<Json<AdminUserSummary>, AppError> {
    #[derive(sqlx::FromRow)]
    struct TargetRow {
        role: String,
        is_admin: bool,
        ai_approved: bool,
    }

    let target: TargetRow = sqlx::query_as(
        r#"
        SELECT m.role, u.is_admin, m.ai_approved
        FROM account_memberships m
        JOIN users u ON u.id = m.user_id
        WHERE m.user_id = $1 AND m.account_id = $2
        "#,
    )
    .bind(member_id)
    .bind(auth.account_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Member not found in this account".to_string()))?;

    let next_role = match req.role.as_deref() {
        Some(r) => normalize_role(r)?,
        None => target.role.clone(),
    };
    let next_ai = req.ai_approved.unwrap_or(target.ai_approved);

    if target.is_admin && !next_ai {
        return Err(AppError::BadRequest(
            "Super-admin accounts always have AI enabled".to_string(),
        ));
    }

    sqlx::query(
        "UPDATE account_memberships SET role = $3, ai_approved = $4 WHERE user_id = $1 AND account_id = $2",
    )
    .bind(member_id)
    .bind(auth.account_id)
    .bind(&next_role)
    .bind(next_ai)
    .execute(&state.pool)
    .await?;

    sqlx::query(
        "UPDATE users SET role = $3, ai_approved = $4 WHERE id = $1 AND account_id = $2",
    )
    .bind(member_id)
    .bind(auth.account_id)
    .bind(&next_role)
    .bind(next_ai)
    .execute(&state.pool)
    .await?;

    let updated: AdminUserSummary = sqlx::query_as(
        r#"
        SELECT
            u.id,
            m.account_id,
            m.role,
            u.username,
            u.email,
            u.display_name,
            u.is_admin,
            (u.is_admin OR m.ai_approved) AS ai_approved,
            u.total_xp,
            (SELECT COUNT(*) FROM topics t WHERE t.creator_id = u.id AND t.account_id = m.account_id) AS topics_created,
            m.created_at
        FROM account_memberships m
        JOIN users u ON u.id = m.user_id
        WHERE m.user_id = $1 AND m.account_id = $2
        "#,
    )
    .bind(member_id)
    .bind(auth.account_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(updated))
}

pub async fn list_account_invites(
    State(state): State<AppState>,
    AccountAdminUser(auth): AccountAdminUser,
) -> Result<Json<Vec<AccountInviteDto>>, AppError> {
    let invites: Vec<AccountInviteDto> = sqlx::query_as(
        "SELECT * FROM account_invites WHERE account_id = $1 ORDER BY created_at DESC",
    )
    .bind(auth.account_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(invites))
}

pub async fn create_account_invite(
    State(state): State<AppState>,
    AccountAdminUser(auth): AccountAdminUser,
    Json(req): Json<CreateInviteRequest>,
) -> Result<Json<AccountInviteDto>, AppError> {
    if !auth.is_admin && !auth.account_invites_enabled {
        return Err(AppError::Forbidden(
            "Super-admin approval is required before this account can invite other members"
                .to_string(),
        ));
    }

    let role = normalize_role(&req.role)?;
    let max_uses = req.max_uses.filter(|&m| m > 0);
    let expires_at = req
        .expires_in_days
        .filter(|&d| d > 0)
        .map(|d| Utc::now() + Duration::days(d));

    let code = random_invite_code();
    let invite: AccountInviteDto = sqlx::query_as(
        r#"
        INSERT INTO account_invites (id, account_id, code, role, created_by_user_id, max_uses, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(auth.account_id)
    .bind(&code)
    .bind(&role)
    .bind(auth.id)
    .bind(max_uses)
    .bind(expires_at)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(invite))
}

pub async fn delete_account_invite(
    State(state): State<AppState>,
    AccountAdminUser(auth): AccountAdminUser,
    Path(invite_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let res = sqlx::query("DELETE FROM account_invites WHERE id = $1 AND account_id = $2")
        .bind(invite_id)
        .bind(auth.account_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Invite not found".to_string()));
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn list_parent_student_links(
    State(state): State<AppState>,
    AccountAdminUser(auth): AccountAdminUser,
) -> Result<Json<Vec<ParentStudentLinkDto>>, AppError> {
    let links: Vec<ParentStudentLinkDto> = sqlx::query_as(
        r#"
        SELECT
            l.id,
            l.account_id,
            l.parent_id,
            p.username AS parent_username,
            p.display_name AS parent_display_name,
            l.student_id,
            s.username AS student_username,
            s.display_name AS student_display_name,
            l.created_at
        FROM parent_student_links l
        JOIN users p ON p.id = l.parent_id
        JOIN users s ON s.id = l.student_id
        WHERE l.account_id = $1
        ORDER BY l.created_at DESC
        "#,
    )
    .bind(auth.account_id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(links))
}

pub async fn create_parent_student_link(
    State(state): State<AppState>,
    AccountAdminUser(auth): AccountAdminUser,
    Json(req): Json<CreateParentStudentLinkRequest>,
) -> Result<Json<ParentStudentLinkDto>, AppError> {
    let parent_ok: Option<(String,)> =
        sqlx::query_as("SELECT role FROM account_memberships WHERE user_id = $1 AND account_id = $2")
            .bind(req.parent_id)
            .bind(auth.account_id)
            .fetch_optional(&state.pool)
            .await?;
    let student_ok: Option<(String,)> =
        sqlx::query_as("SELECT role FROM account_memberships WHERE user_id = $1 AND account_id = $2")
            .bind(req.student_id)
            .bind(auth.account_id)
            .fetch_optional(&state.pool)
            .await?;

    if parent_ok.as_ref().map(|r| r.0.as_str()) != Some("parent") {
        return Err(AppError::BadRequest(
            "Selected parent user must have the 'parent' role in this account".to_string(),
        ));
    }
    if student_ok.as_ref().map(|r| r.0.as_str()) != Some("student") {
        return Err(AppError::BadRequest(
            "Selected student user must have the 'student' role in this account".to_string(),
        ));
    }

    let id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO parent_student_links (id, account_id, parent_id, student_id)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (parent_id, student_id) DO NOTHING
        "#,
    )
    .bind(id)
    .bind(auth.account_id)
    .bind(req.parent_id)
    .bind(req.student_id)
    .execute(&state.pool)
    .await?;

    let link: ParentStudentLinkDto = sqlx::query_as(
        r#"
        SELECT
            l.id,
            l.account_id,
            l.parent_id,
            p.username AS parent_username,
            p.display_name AS parent_display_name,
            l.student_id,
            s.username AS student_username,
            s.display_name AS student_display_name,
            l.created_at
        FROM parent_student_links l
        JOIN users p ON p.id = l.parent_id
        JOIN users s ON s.id = l.student_id
        WHERE l.account_id = $1 AND l.parent_id = $2 AND l.student_id = $3
        "#,
    )
    .bind(auth.account_id)
    .bind(req.parent_id)
    .bind(req.student_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(link))
}

pub async fn delete_parent_student_link(
    State(state): State<AppState>,
    AccountAdminUser(auth): AccountAdminUser,
    Path(link_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let res = sqlx::query("DELETE FROM parent_student_links WHERE id = $1 AND account_id = $2")
        .bind(link_id)
        .bind(auth.account_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Link not found".to_string()));
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn list_accessible_students(
    State(state): State<AppState>,
    EducatorUser(auth): EducatorUser,
) -> Result<Json<Vec<StudentSummaryDto>>, AppError> {
    let students: Vec<StudentSummaryDto> = if auth.role == "parent" && !auth.is_admin {
        sqlx::query_as(
            r#"
            SELECT u.id, u.username, u.display_name, u.email, u.total_xp, u.current_streak
            FROM parent_student_links l
            JOIN account_memberships m ON m.user_id = l.student_id AND m.account_id = l.account_id
            JOIN users u ON u.id = l.student_id
            WHERE l.account_id = $1 AND l.parent_id = $2 AND m.role = 'student'
            ORDER BY u.display_name ASC
            "#,
        )
        .bind(auth.account_id)
        .bind(auth.id)
        .fetch_all(&state.pool)
        .await?
    } else {
        sqlx::query_as(
            r#"
            SELECT u.id, u.username, u.display_name, u.email, u.total_xp, u.current_streak
            FROM account_memberships m
            JOIN users u ON u.id = m.user_id
            WHERE m.account_id = $1 AND m.role = 'student'
            ORDER BY u.display_name ASC
            "#,
        )
        .bind(auth.account_id)
        .fetch_all(&state.pool)
        .await?
    };

    Ok(Json(students))
}

// ── Platform Super-Admin Account Management ─────────────────────────────────

pub async fn admin_list_accounts(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
) -> Result<Json<Vec<AdminAccountSummary>>, AppError> {
    let rows: Vec<AdminAccountSummary> = sqlx::query_as(
        r#"
        SELECT
            a.id,
            a.name,
            a.ai_enabled,
            a.invites_enabled,
            a.allowed_game_mode,
            a.student_library_access,
            (SELECT COUNT(*) FROM account_memberships m WHERE m.account_id = a.id) AS members_count,
            (SELECT COUNT(*) FROM account_memberships m WHERE m.account_id = a.id AND m.role = 'student') AS students_count,
            (SELECT COUNT(*) FROM topics t WHERE t.account_id = a.id) AS topics_count,
            (SELECT u.username FROM account_memberships m JOIN users u ON u.id = m.user_id WHERE m.account_id = a.id AND m.role = 'admin' ORDER BY m.created_at ASC LIMIT 1) AS admin_username,
            (SELECT u.email FROM account_memberships m JOIN users u ON u.id = m.user_id WHERE m.account_id = a.id AND m.role = 'admin' ORDER BY m.created_at ASC LIMIT 1) AS admin_email,
            a.created_at,
            a.updated_at
        FROM accounts a
        ORDER BY a.ai_enabled ASC, a.created_at DESC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(rows))
}

pub async fn admin_update_account(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Path(account_id): Path<Uuid>,
    Json(req): Json<AdminUpdateAccountRequest>,
) -> Result<Json<AdminAccountSummary>, AppError> {
    let current: AccountRow = sqlx::query_as("SELECT * FROM accounts WHERE id = $1")
        .bind(account_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Account not found".to_string()))?;

    let name = req
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or(current.name);
    let ai_enabled = req.ai_enabled.unwrap_or(current.ai_enabled);
    let invites_enabled = req.invites_enabled.unwrap_or(current.invites_enabled);
    let allowed_game_mode = match req.allowed_game_mode.as_deref() {
        Some(v) => normalize_game_mode(v)?,
        None => current.allowed_game_mode,
    };
    let student_library_access = match req.student_library_access.as_deref() {
        Some(v) => normalize_library_access(v)?,
        None => current.student_library_access,
    };

    let mut tx = state.pool.begin().await?;

    sqlx::query(
        r#"
        UPDATE accounts
        SET name = $2,
            ai_enabled = $3,
            invites_enabled = $4,
            allowed_game_mode = $5,
            student_library_access = $6,
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(account_id)
    .bind(&name)
    .bind(ai_enabled)
    .bind(invites_enabled)
    .bind(&allowed_game_mode)
    .bind(&student_library_access)
    .execute(&mut *tx)
    .await?;

    // When Super-Admin enables AI for an account, also ensure its account admins have ai_approved = TRUE
    if ai_enabled && !current.ai_enabled {
        sqlx::query(
            "UPDATE account_memberships SET ai_approved = TRUE WHERE account_id = $1 AND role = 'admin'",
        )
        .bind(account_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "UPDATE users SET ai_approved = TRUE WHERE account_id = $1 AND role = 'admin'",
        )
        .bind(account_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let summary: AdminAccountSummary = sqlx::query_as(
        r#"
        SELECT
            a.id,
            a.name,
            a.ai_enabled,
            a.invites_enabled,
            a.allowed_game_mode,
            a.student_library_access,
            (SELECT COUNT(*) FROM account_memberships m WHERE m.account_id = a.id) AS members_count,
            (SELECT COUNT(*) FROM account_memberships m WHERE m.account_id = a.id AND m.role = 'student') AS students_count,
            (SELECT COUNT(*) FROM topics t WHERE t.account_id = a.id) AS topics_count,
            (SELECT u.username FROM account_memberships m JOIN users u ON u.id = m.user_id WHERE m.account_id = a.id AND m.role = 'admin' ORDER BY m.created_at ASC LIMIT 1) AS admin_username,
            (SELECT u.email FROM account_memberships m JOIN users u ON u.id = m.user_id WHERE m.account_id = a.id AND m.role = 'admin' ORDER BY m.created_at ASC LIMIT 1) AS admin_email,
            a.created_at,
            a.updated_at
        FROM accounts a
        WHERE a.id = $1
        "#,
    )
    .bind(account_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(summary))
}

pub async fn admin_list_account_members(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Path(account_id): Path<Uuid>,
) -> Result<Json<Vec<AdminUserSummary>>, AppError> {
    let members = fetch_account_members(&state.pool, account_id).await?;
    Ok(Json(members))
}

pub async fn admin_delete_account(
    State(state): State<AppState>,
    AdminUser(auth): AdminUser,
    Path(account_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    if account_id == auth.account_id {
        return Err(AppError::BadRequest(
            "You cannot delete your own active account".to_string(),
        ));
    }

    let res = sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(account_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Account not found".to_string()));
    }

    Ok(Json(json!({ "ok": true })))
}
