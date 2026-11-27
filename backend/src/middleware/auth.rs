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
    pub is_admin: bool,
    pub ai_approved: bool,
}

impl AuthUser {
    pub fn can_use_ai(&self) -> bool {
        self.is_admin || self.ai_approved
    }
}

#[derive(Debug, Clone)]
pub struct AdminUser(pub AuthUser);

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

        let row: Option<(bool, bool)> =
            sqlx::query_as("SELECT is_admin, ai_approved FROM users WHERE id = $1")
                .bind(claims.sub)
                .fetch_optional(&state.pool)
                .await?;

        let (is_admin, ai_approved) =
            row.ok_or_else(|| AppError::Unauthorized("User account no longer exists".to_string()))?;

        Ok(AuthUser {
            id: claims.sub,
            is_admin,
            ai_approved,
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
                "Admin privileges are required for this action".to_string(),
            ));
        }
        Ok(AdminUser(user))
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
                "Admin approval is required to generate topics or use AI chat".to_string(),
            ));
        }
        Ok(AiApprovedUser(user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_use_ai_requires_admin_or_approval() {
        let unapproved = AuthUser {
            id: Uuid::nil(),
            is_admin: false,
            ai_approved: false,
        };
        assert!(!unapproved.can_use_ai());

        let approved = AuthUser {
            id: Uuid::nil(),
            is_admin: false,
            ai_approved: true,
        };
        assert!(approved.can_use_ai());

        let admin_unflagged = AuthUser {
            id: Uuid::nil(),
            is_admin: true,
            ai_approved: false,
        };
        assert!(admin_unflagged.can_use_ai());

        let admin_flagged = AuthUser {
            id: Uuid::nil(),
            is_admin: true,
            ai_approved: true,
        };
        assert!(admin_flagged.can_use_ai());
    }
}
