use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use axum_extra::extract::CookieJar;
use uuid::Uuid;

use crate::{crypto::verify_jwt, error::AppError, state::AppState};

pub const AUTH_COOKIE_NAME: &str = "brainsprout_token";

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: Uuid,
    pub account_id: Uuid,
    pub role: String,
    pub is_admin: bool,
    pub ai_approved: bool,
    pub account_ai_enabled: bool,
    pub account_invites_enabled: bool,
    pub allowed_game_mode: String,
    pub student_library_access: String,
}

impl AuthUser {
    pub fn is_account_admin(&self) -> bool {
        self.is_admin || self.role == "admin"
    }

    pub fn is_student(&self) -> bool {
        !self.is_admin && self.role == "student"
    }

    pub fn can_create_lessons(&self) -> bool {
        self.is_admin || matches!(self.role.as_str(), "admin" | "teacher" | "parent")
    }

    pub fn can_view_copilot(&self) -> bool {
        self.can_create_lessons()
    }

    pub fn can_use_ai(&self) -> bool {
        if self.is_admin {
            return true;
        }
        if !self.account_ai_enabled {
            return false;
        }
        self.ai_approved || self.role == "student"
    }
}

#[derive(Debug, Clone)]
pub struct AdminUser(pub AuthUser);

#[derive(Debug, Clone)]
pub struct AccountAdminUser(pub AuthUser);

#[derive(Debug, Clone)]
pub struct EducatorUser(pub AuthUser);

#[derive(Debug, Clone)]
pub struct EducatorAiUser(pub AuthUser);

#[derive(Debug, Clone)]
pub struct AiApprovedUser(pub AuthUser);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let cookie_token = jar.get(AUTH_COOKIE_NAME).map(|c| c.value().to_string());

        let bearer_token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .map(|s| s.trim().to_string());

        let token = cookie_token
            .or(bearer_token)
            .ok_or_else(|| AppError::Unauthorized("Authentication required".to_string()))?;

        let claims = verify_jwt(&token, &state.config.jwt_secret)?;

        #[derive(sqlx::FromRow)]
        struct AuthRow {
            account_id: Uuid,
            role: String,
            is_admin: bool,
            ai_approved: bool,
            account_ai_enabled: bool,
            account_invites_enabled: bool,
            allowed_game_mode: String,
            student_library_access: String,
        }

        let row: Option<AuthRow> = sqlx::query_as(
            r#"
            SELECT
                u.account_id,
                u.role,
                u.is_admin,
                u.ai_approved,
                a.ai_enabled AS account_ai_enabled,
                a.invites_enabled AS account_invites_enabled,
                a.allowed_game_mode,
                a.student_library_access
            FROM users u
            JOIN accounts a ON a.id = u.account_id
            WHERE u.id = $1
            "#,
        )
        .bind(claims.sub)
        .fetch_optional(&state.pool)
        .await?;

        let row =
            row.ok_or_else(|| AppError::Unauthorized("User account no longer exists".to_string()))?;

        Ok(AuthUser {
            id: claims.sub,
            account_id: row.account_id,
            role: row.role,
            is_admin: row.is_admin,
            ai_approved: row.ai_approved,
            account_ai_enabled: row.account_ai_enabled,
            account_invites_enabled: row.account_invites_enabled,
            allowed_game_mode: row.allowed_game_mode,
            student_library_access: row.student_library_access,
        })
    }
}

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if !user.is_admin {
            return Err(AppError::Forbidden(
                "Super-admin privileges are required for this action".to_string(),
            ));
        }
        Ok(AdminUser(user))
    }
}

impl FromRequestParts<AppState> for AccountAdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if !user.is_account_admin() {
            return Err(AppError::Forbidden(
                "Account admin privileges are required for this action".to_string(),
            ));
        }
        Ok(AccountAdminUser(user))
    }
}

impl FromRequestParts<AppState> for EducatorUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if !user.can_create_lessons() {
            return Err(AppError::Forbidden(
                "Students cannot create, edit, publish, or assign lessons".to_string(),
            ));
        }
        Ok(EducatorUser(user))
    }
}

impl FromRequestParts<AppState> for EducatorAiUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if !user.can_create_lessons() {
            return Err(AppError::Forbidden(
                "Students cannot generate or edit lessons".to_string(),
            ));
        }
        if !user.can_use_ai() {
            return Err(AppError::Forbidden(
                "Super-admin approval is required for your account to use AI generation"
                    .to_string(),
            ));
        }
        Ok(EducatorAiUser(user))
    }
}

impl FromRequestParts<AppState> for AiApprovedUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if !user.can_use_ai() {
            return Err(AppError::Forbidden(
                "Super-admin approval is required for your account to use AI".to_string(),
            ));
        }
        Ok(AiApprovedUser(user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_user(role: &str, is_admin: bool, ai_approved: bool, account_ai_enabled: bool) -> AuthUser {
        AuthUser {
            id: Uuid::nil(),
            account_id: Uuid::nil(),
            role: role.to_string(),
            is_admin,
            ai_approved,
            account_ai_enabled,
            account_invites_enabled: account_ai_enabled,
            allowed_game_mode: "both".to_string(),
            student_library_access: "account_and_public".to_string(),
        }
    }

    #[test]
    fn ai_and_role_permissions_work_as_expected() {
        let unapproved_acct_admin = make_user("admin", false, false, false);
        assert!(!unapproved_acct_admin.can_use_ai());
        assert!(unapproved_acct_admin.can_create_lessons());

        let approved_acct_teacher = make_user("teacher", false, true, true);
        assert!(approved_acct_teacher.can_use_ai());
        assert!(approved_acct_teacher.can_create_lessons());
        assert!(approved_acct_teacher.can_view_copilot());

        let student_in_approved_acct = make_user("student", false, false, true);
        assert!(student_in_approved_acct.can_use_ai());
        assert!(!student_in_approved_acct.can_create_lessons());
        assert!(!student_in_approved_acct.can_view_copilot());

        let student_in_unapproved_acct = make_user("student", false, false, false);
        assert!(!student_in_unapproved_acct.can_use_ai());

        let super_admin = make_user("admin", true, false, false);
        assert!(super_admin.can_use_ai());
        assert!(super_admin.is_account_admin());
    }
}
