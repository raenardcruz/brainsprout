use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct CreateDirectShareRequest {
    pub identifier: String,
}

#[derive(Debug, Deserialize)]
pub struct ToggleShareLinkRequest {
    pub enabled: bool,
    pub regenerate: Option<bool>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct TopicShareEntry {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub shared_with_user_id: Uuid,
    pub shared_with_username: String,
    pub shared_with_display_name: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct TopicSharesResponse {
    pub share_code: String,
    pub share_link_enabled: bool,
    pub direct_shares: Vec<TopicShareEntry>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PendingShareInvite {
    pub share_id: Uuid,
    pub topic_id: Uuid,
    pub topic_title: String,
    pub topic_description: String,
    pub icon_emoji: String,
    pub difficulty: String,
    pub shared_by_username: String,
    pub shared_by_display_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct SharePreviewDto {
    pub topic_id: Uuid,
    pub title: String,
    pub description: String,
    pub difficulty: String,
    pub icon_emoji: String,
    pub accent_color: String,
    pub creator_username: String,
    pub creator_display_name: String,
    pub total_units: i64,
    pub total_levels: i64,
    pub already_enrolled: bool,
}

#[derive(Debug, Deserialize)]
pub struct AssignTopicRequest {
    pub student_ids: Vec<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct AssignTopicResponse {
    pub assigned_count: usize,
}
