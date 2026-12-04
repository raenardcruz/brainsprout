use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct CreateTopicDocumentInput {
    pub filename: String,
    #[serde(default)]
    pub mime_type: String,
    pub content_base64: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateTopicRequest {
    #[serde(default)]
    pub prompt: String,
    pub difficulty: Option<String>,
    pub learning_goal: Option<String>,
    pub units_count: Option<i32>,
    #[serde(default)]
    pub activity_mode: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub is_public: Option<bool>,
    #[serde(default)]
    pub visibility: Option<String>,
    #[serde(default)]
    pub biome: Option<String>,
    #[serde(default)]
    pub age_band: Option<String>,
    #[serde(default)]
    pub documents: Vec<CreateTopicDocumentInput>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTopicTagsRequest {
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct PublishTopicRequest {
    pub is_public: Option<bool>,
    pub visibility: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct TopicDocumentRow {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub text_content: Option<String>,
    pub binary_base64: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct TopicDocumentMetaDto {
    pub id: Uuid,
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: i32,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct TopicRow {
    pub id: Uuid,
    pub account_id: Uuid,
    pub creator_id: Uuid,
    pub title: String,
    pub prompt: String,
    pub description: String,
    pub difficulty: String,
    pub icon_emoji: String,
    pub accent_color: String,
    pub learning_goal: String,
    pub generation_status: String,
    pub share_code: String,
    pub share_link_enabled: bool,
    pub is_public: bool,
    pub visibility: String,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub activity_mode: String,
    pub biome: String,
    pub age_band: String,
    pub source_type: String,
    pub quality_score: Option<i32>,
    pub quality_report: Option<Value>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct UnitRow {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub order_index: i32,
    pub title: String,
    pub description: String,
    pub color_theme: String,
    pub building_type: String,
    pub learning_objectives: Value,
    pub generation_status: String,
    pub generation_stage: String,
    pub generation_error: Option<String>,
    pub quality_score: Option<i32>,
    pub quality_report: Option<Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct LevelRow {
    pub id: Uuid,
    pub unit_id: Uuid,
    pub topic_id: Uuid,
    pub order_index: i32,
    pub title: String,
    pub subtitle: String,
    pub level_type: String,
    pub difficulty: String,
    pub xp_reward: i32,
    pub needs_image: bool,
    pub image_prompt: Option<String>,
    pub image_url: Option<String>,
    pub image_status: String,
    pub content_json: Option<Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct TopicSummaryDto {
    pub id: Uuid,
    pub creator_id: Uuid,
    pub creator_username: String,
    pub role: String,
    pub title: String,
    pub prompt: String,
    pub description: String,
    pub difficulty: String,
    pub icon_emoji: String,
    pub accent_color: String,
    pub learning_goal: String,
    pub activity_mode: String,
    pub biome: String,
    pub age_band: String,
    pub source_type: String,
    pub document_count: i64,
    pub generation_status: String,
    pub quality_score: Option<i32>,
    pub quality_report: Option<Value>,
    pub share_code: String,
    pub share_link_enabled: bool,
    pub is_public: bool,
    pub visibility: String,
    pub published_at: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
    pub total_units: i64,
    pub ready_units: i64,
    pub total_levels: i64,
    pub levels_completed: i32,
    pub total_xp: i32,
    pub total_score: i32,
    pub island_wood: i32,
    pub island_stone: i32,
    pub island_shields: i32,
    pub due_mistakes_count: i64,
    pub last_played_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LevelWithProgressDto {
    pub id: Uuid,
    pub unit_id: Uuid,
    pub order_index: i32,
    pub title: String,
    pub subtitle: String,
    pub level_type: String,
    pub difficulty: String,
    pub xp_reward: i32,
    pub needs_image: bool,
    pub image_prompt: Option<String>,
    pub image_url: Option<String>,
    pub image_status: String,
    pub content_json: Option<Value>,
    pub unlocked: bool,
    pub completed: bool,
    pub best_score: i32,
    pub best_accuracy: f32,
    pub stars: i32,
    pub xp_earned: i32,
    pub attempts: i32,
    pub island_reward_claimed: bool,
}

#[derive(Debug, Serialize)]
pub struct UnitWithLevelsDto {
    pub id: Uuid,
    pub order_index: i32,
    pub title: String,
    pub description: String,
    pub color_theme: String,
    pub building_type: String,
    pub learning_objectives: Value,
    pub generation_status: String,
    pub generation_stage: String,
    pub generation_error: Option<String>,
    pub quality_score: Option<i32>,
    pub quality_report: Option<Value>,
    pub levels: Vec<LevelWithProgressDto>,
}

#[derive(Debug, Serialize)]
pub struct TopicDetailDto {
    pub id: Uuid,
    pub creator_id: Uuid,
    pub creator_username: String,
    pub role: String,
    pub title: String,
    pub prompt: String,
    pub description: String,
    pub difficulty: String,
    pub icon_emoji: String,
    pub accent_color: String,
    pub learning_goal: String,
    pub activity_mode: String,
    pub biome: String,
    pub age_band: String,
    pub source_type: String,
    pub generation_status: String,
    pub quality_score: Option<i32>,
    pub quality_report: Option<Value>,
    pub share_code: String,
    pub share_link_enabled: bool,
    pub is_public: bool,
    pub visibility: String,
    pub published_at: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
    pub enrollment_xp: i32,
    pub enrollment_score: i32,
    pub levels_completed: i32,
    pub island_wood: i32,
    pub island_stone: i32,
    pub island_shields: i32,
    pub due_mistakes_count: i64,
    pub documents: Vec<TopicDocumentMetaDto>,
    pub units: Vec<UnitWithLevelsDto>,
}

#[derive(Debug, Deserialize)]
pub struct SubmitLevelRequest {
    pub score: i32,
    pub accuracy: f32,
    pub max_combo: i32,
    pub hearts_remaining: i32,
    pub missed_exercise_ids: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SubmitLevelResponse {
    pub xp_earned: i32,
    pub score_earned: i32,
    pub stars: i32,
    pub user_total_xp: i32,
    pub current_streak: i32,
    pub longest_streak: i32,
    pub hearts: i32,
    pub queued_mistakes: usize,
    pub wood_reward: i32,
    pub stone_reward: i32,
    pub shield_reward: i32,
    pub reward_newly_claimed: bool,
    pub unit_completed: bool,
    pub island_wood: i32,
    pub island_stone: i32,
    pub island_shields: i32,
    pub weekly_active_days: i32,
    pub weekly_streak_goal: i32,
    pub streak_freezes_remaining: i32,
    pub streak_freeze_used: bool,
}

#[derive(Debug, Serialize)]
pub struct CopilotActivityDayDto {
    pub date: String,
    pub weekday: String,
    pub active: bool,
    pub xp_earned: i32,
    pub levels_completed: i32,
}

#[derive(Debug, Serialize)]
pub struct CopilotTrickyConceptDto {
    pub mistake_id: Uuid,
    pub topic_id: Uuid,
    pub topic_title: String,
    pub level_id: Uuid,
    pub level_title: String,
    pub exercise_type: String,
    pub prompt: String,
    pub explanation: String,
    pub misconception_note: String,
    pub times_missed: i32,
    pub times_reviewed: i32,
    pub due_now: bool,
}

#[derive(Debug, Serialize)]
pub struct CopilotTopicBreakdownDto {
    pub topic_id: Uuid,
    pub title: String,
    pub icon_emoji: String,
    pub age_band: String,
    pub levels_completed: i32,
    pub total_levels: i64,
    pub avg_accuracy: f32,
    pub tricky_count: i64,
    pub foggy_units: usize,
    pub fog_shield_until: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct CopilotInsightsResponse {
    pub learner_id: Uuid,
    pub display_name: String,
    pub username: String,
    pub learner_age_band: String,
    pub practice_mode: String,
    pub current_streak: i32,
    pub weekly_active_days: i32,
    pub weekly_streak_goal: i32,
    pub streak_freezes_remaining: i32,
    pub total_xp: i32,
    pub total_levels_completed: i64,
    pub average_accuracy: f32,
    pub active_fog_units: usize,
    pub activity_days: Vec<CopilotActivityDayDto>,
    pub tricky_concepts: Vec<CopilotTrickyConceptDto>,
    pub topic_breakdown: Vec<CopilotTopicBreakdownDto>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct MistakeReviewDto {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub level_id: Uuid,
    pub exercise_id: String,
    pub exercise_snapshot: Value,
    pub times_missed: i32,
    pub times_reviewed: i32,
    pub interval_days: i32,
    pub next_review_at: DateTime<Utc>,
    pub topic_title: Option<String>,
    pub level_title: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReviewMistakeRequest {
    pub was_correct: bool,
}

#[derive(Debug, Serialize)]
pub struct ReviewMistakeResponse {
    pub xp_earned: i32,
    pub hearts: i32,
    pub next_interval_days: i32,
    pub next_review_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct PublicTopicDto {
    pub id: Uuid,
    pub creator_id: Uuid,
    pub creator_username: String,
    pub creator_display_name: String,
    pub title: String,
    pub description: String,
    pub difficulty: String,
    pub icon_emoji: String,
    pub accent_color: String,
    pub learning_goal: String,
    pub activity_mode: String,
    pub biome: String,
    pub document_count: i64,
    pub generation_status: String,
    pub total_units: i64,
    pub ready_units: i64,
    pub total_levels: i64,
    pub learners_count: i64,
    pub tags: Vec<String>,
    pub already_enrolled: bool,
    pub visibility: String,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct TagSummaryDto {
    pub name: String,
    pub topic_count: i64,
}

#[derive(Debug, Serialize)]
pub struct PublicLibraryResponse {
    pub topics: Vec<PublicTopicDto>,
    pub available_tags: Vec<TagSummaryDto>,
}
