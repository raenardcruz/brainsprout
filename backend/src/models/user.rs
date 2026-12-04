use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct UserRow {
    pub id: Uuid,
    pub account_id: Uuid,
    pub role: String,
    pub username: String,
    pub email: String,
    pub display_name: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub is_admin: bool,
    pub ai_approved: bool,
    pub total_xp: i32,
    pub current_streak: i32,
    pub longest_streak: i32,
    pub last_active_date: Option<NaiveDate>,
    pub hearts: i32,
    pub daily_xp_goal: i32,
    pub sound_enabled: bool,
    pub sound_volume: f32,
    pub review_streak: i32,
    pub bgm_enabled: bool,
    pub bgm_volume: f32,
    pub preferred_game_mode: String,
    pub learner_age_band: String,
    pub practice_mode: String,
    pub weekly_streak_goal: i32,
    pub streak_freezes_remaining: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct AccountMembershipDto {
    pub account_id: Uuid,
    pub account_name: String,
    pub role: String,
    pub ai_approved: bool,
    pub account_ai_enabled: bool,
    pub account_invites_enabled: bool,
    pub allowed_game_mode: String,
    pub student_library_access: String,
}

#[derive(Debug, Serialize)]
pub struct UserProfile {
    pub id: Uuid,
    pub account_id: Uuid,
    pub account_name: String,
    pub role: String,
    pub account_ai_enabled: bool,
    pub account_invites_enabled: bool,
    pub allowed_game_mode: String,
    pub student_library_access: String,
    pub accounts: Vec<AccountMembershipDto>,
    pub username: String,
    pub email: String,
    pub display_name: String,
    pub is_admin: bool,
    pub ai_approved: bool,
    pub total_xp: i32,
    pub current_streak: i32,
    pub longest_streak: i32,
    pub last_active_date: Option<NaiveDate>,
    pub hearts: i32,
    pub daily_xp_goal: i32,
    pub sound_enabled: bool,
    pub sound_volume: f32,
    pub review_streak: i32,
    pub bgm_enabled: bool,
    pub bgm_volume: f32,
    pub preferred_game_mode: String,
    pub learner_age_band: String,
    pub practice_mode: String,
    pub weekly_streak_goal: i32,
    pub weekly_active_days: i32,
    pub streak_freezes_remaining: i32,
    pub created_at: DateTime<Utc>,
}

impl From<UserRow> for UserProfile {
    fn from(row: UserRow) -> Self {
        Self {
            id: row.id,
            account_id: row.account_id,
            account_name: String::new(),
            role: row.role,
            account_ai_enabled: false,
            account_invites_enabled: false,
            allowed_game_mode: "both".to_string(),
            student_library_access: "account_and_public".to_string(),
            accounts: Vec::new(),
            username: row.username,
            email: row.email,
            display_name: row.display_name,
            is_admin: row.is_admin,
            ai_approved: row.is_admin || row.ai_approved,
            total_xp: row.total_xp,
            current_streak: row.current_streak,
            longest_streak: row.longest_streak,
            last_active_date: row.last_active_date,
            hearts: row.hearts,
            daily_xp_goal: row.daily_xp_goal,
            sound_enabled: row.sound_enabled,
            sound_volume: row.sound_volume,
            review_streak: row.review_streak,
            bgm_enabled: row.bgm_enabled,
            bgm_volume: row.bgm_volume,
            preferred_game_mode: row.preferred_game_mode,
            learner_age_band: row.learner_age_band,
            practice_mode: row.practice_mode,
            weekly_streak_goal: row.weekly_streak_goal,
            weekly_active_days: 0,
            streak_freezes_remaining: row.streak_freezes_remaining,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct AdminUserSummary {
    pub id: Uuid,
    pub account_id: Uuid,
    pub role: String,
    pub username: String,
    pub email: String,
    pub display_name: String,
    pub is_admin: bool,
    pub ai_approved: bool,
    pub total_xp: i32,
    pub topics_created: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserApprovalRequest {
    pub ai_approved: bool,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub display_name: Option<String>,
    pub password: String,
    pub mode: Option<String>,
    pub account_name: Option<String>,
    pub invite_code: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub identifier: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct SwitchAccountRequest {
    pub account_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct JoinInviteRequest {
    pub invite_code: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePreferencesRequest {
    pub display_name: Option<String>,
    pub daily_xp_goal: Option<i32>,
    pub sound_enabled: Option<bool>,
    pub sound_volume: Option<f32>,
    pub bgm_enabled: Option<bool>,
    pub bgm_volume: Option<f32>,
    pub preferred_game_mode: Option<String>,
    pub learner_age_band: Option<String>,
    pub practice_mode: Option<String>,
    pub weekly_streak_goal: Option<i32>,
}
