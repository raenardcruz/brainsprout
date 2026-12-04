use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct AccountRow {
    pub id: Uuid,
    pub name: String,
    pub ai_enabled: bool,
    pub invites_enabled: bool,
    pub allowed_game_mode: String,
    pub student_library_access: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct AdminAccountSummary {
    pub id: Uuid,
    pub name: String,
    pub ai_enabled: bool,
    pub invites_enabled: bool,
    pub allowed_game_mode: String,
    pub student_library_access: String,
    pub members_count: i64,
    pub students_count: i64,
    pub topics_count: i64,
    pub admin_username: Option<String>,
    pub admin_email: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAccountSettingsRequest {
    pub name: Option<String>,
    pub allowed_game_mode: Option<String>,
    pub student_library_access: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AdminUpdateAccountRequest {
    pub name: Option<String>,
    pub ai_enabled: Option<bool>,
    pub invites_enabled: Option<bool>,
    pub allowed_game_mode: Option<String>,
    pub student_library_access: Option<String>,
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct AccountInviteDto {
    pub id: Uuid,
    pub account_id: Uuid,
    pub code: String,
    pub role: String,
    pub created_by_user_id: Uuid,
    pub max_uses: Option<i32>,
    pub uses_count: i32,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateInviteRequest {
    pub role: String,
    pub max_uses: Option<i32>,
    pub expires_in_days: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct InvitePreviewDto {
    pub code: String,
    pub account_id: Uuid,
    pub account_name: String,
    pub role: String,
    pub valid: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateMemberRequest {
    pub username: String,
    pub email: String,
    pub display_name: Option<String>,
    pub password: String,
    pub role: String,
    pub ai_approved: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMemberRequest {
    pub role: Option<String>,
    pub ai_approved: Option<bool>,
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct ParentStudentLinkDto {
    pub id: Uuid,
    pub account_id: Uuid,
    pub parent_id: Uuid,
    pub parent_username: String,
    pub parent_display_name: String,
    pub student_id: Uuid,
    pub student_username: String,
    pub student_display_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateParentStudentLinkRequest {
    pub parent_id: Uuid,
    pub student_id: Uuid,
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct StudentSummaryDto {
    pub id: Uuid,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub total_xp: i32,
    pub current_streak: i32,
}
