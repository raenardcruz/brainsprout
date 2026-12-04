use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserUnitIslandStateRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub topic_id: Uuid,
    pub unit_id: Uuid,
    pub position_x: f32,
    pub position_y: f32,
    pub position_z: f32,
    pub upgrade_level: i32,
    pub mastery_level: i32,
    pub last_reviewed_at: Option<DateTime<Utc>>,
    pub next_review_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UnitReviewQuestionRow {
    pub id: Uuid,
    pub unit_id: Uuid,
    pub prompt: String,
    pub options: serde_json::Value,
    pub correct_option: i32,
    pub explanation: String,
    pub is_ai_generated: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Custom3dModelRow {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub file_name: String,
    pub storage_ref: String,
    pub original_file_name: String,
    pub mime_type: String,
    pub file_size_bytes: i64,
    pub wood_cost: i32,
    pub stone_cost: i32,
    pub scale: f32,
    pub y_offset: f32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Custom3dModelDto {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub file_name: String,
    pub model_url: String,
    pub original_file_name: String,
    pub mime_type: String,
    pub file_size_bytes: i64,
    pub wood_cost: i32,
    pub stone_cost: i32,
    pub scale: f32,
    pub y_offset: f32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserIslandStructureRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub topic_id: Uuid,
    pub title: String,
    pub summary_content: String,
    pub building_type: String,
    pub custom_model_id: Option<Uuid>,
    pub position_x: f32,
    pub position_y: f32,
    pub position_z: f32,
    pub wood_cost: i32,
    pub stone_cost: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct IslandStructureDto {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub title: String,
    pub summary_content: String,
    pub building_type: String,
    pub custom_model_id: Option<Uuid>,
    pub custom_model_url: Option<String>,
    pub custom_model_scale: Option<f32>,
    pub custom_model_y_offset: Option<f32>,
    pub position_x: f32,
    pub position_y: f32,
    pub position_z: f32,
    pub wood_cost: i32,
    pub stone_cost: i32,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct IslandDecorDto {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub asset_type: String,
    pub position_x: f32,
    pub position_y: f32,
    pub position_z: f32,
    pub rotation_y: f32,
    pub scale: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct IslandLevelSummaryDto {
    pub id: Uuid,
    pub unit_id: Uuid,
    pub order_index: i32,
    pub title: String,
    pub subtitle: String,
    pub level_type: String,
    pub difficulty: String,
    pub xp_reward: i32,
    pub reward_type: String,
    pub reward_amount: i32,
    pub completed: bool,
    pub best_score: i32,
    pub best_accuracy: f32,
    pub stars: i32,
    pub attempts: i32,
    pub island_reward_claimed: bool,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct IslandUnitDto {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub order_index: i32,
    pub title: String,
    pub description: String,
    pub color_theme: String,
    pub building_type: String,
    pub status: String, // "built" | "ready" | "locked"
    pub generation_status: String,
    pub position_x: f32,
    pub position_y: f32,
    pub position_z: f32,
    pub upgrade_level: i32,
    pub mastery_level: i32,
    pub last_reviewed_at: Option<DateTime<Utc>>,
    pub next_review_at: Option<DateTime<Utc>>,
    pub is_foggy: bool,
    pub fog_intensity: f32,
    pub overdue_hours: f32,
    pub due_mistakes_count: i64,
    pub levels_total: usize,
    pub levels_completed: usize,
    pub levels: Vec<IslandLevelSummaryDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct IslandTopicDto {
    pub id: Uuid,
    pub role: String,
    pub title: String,
    pub description: String,
    pub difficulty: String,
    pub icon_emoji: String,
    pub accent_color: String,
    pub biome: String,
    pub is_public: bool,
    pub tags: Vec<String>,
    pub island_wood: i32,
    pub island_stone: i32,
    pub island_shields: i32,
    pub fog_shield_until: Option<DateTime<Utc>>,
    pub position_x: f32,
    pub position_z: f32,
    pub sort_order: i32,
    pub progress_percent: i32,
    pub total_units: usize,
    pub completed_units: usize,
    pub total_levels: usize,
    pub completed_levels: usize,
    pub due_reviews_count: usize,
    pub due_mistakes_count: i64,
    pub units: Vec<IslandUnitDto>,
    pub structures: Vec<IslandStructureDto>,
    pub decor: Vec<IslandDecorDto>,
}

#[derive(Debug, Serialize)]
pub struct ArchipelagoUserSummary {
    pub id: Uuid,
    pub username: String,
    pub display_name: String,
    pub is_admin: bool,
    pub ai_approved: bool,
    pub total_xp: i32,
    pub current_streak: i32,
    pub review_streak: i32,
    pub hearts: i32,
}

#[derive(Debug, Serialize)]
pub struct ArchipelagoStateResponse {
    pub server_time: DateTime<Utc>,
    pub user: ArchipelagoUserSummary,
    pub islands: Vec<IslandTopicDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BuiltInBlueprintDto {
    pub building_type: String,
    pub name: String,
    pub description: String,
    pub wood_cost: i32,
    pub stone_cost: i32,
}

#[derive(Debug, Serialize)]
pub struct StructureCatalogResponse {
    pub built_in: Vec<BuiltInBlueprintDto>,
    pub custom_models: Vec<Custom3dModelDto>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCustom3dModelRequest {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub wood_cost: i32,
    pub stone_cost: i32,
    pub scale: Option<f32>,
    pub y_offset: Option<f32>,
}

#[derive(Debug, Deserialize)]
pub struct CreateIslandStructureRequest {
    pub title: String,
    #[serde(default)]
    pub summary_content: String,
    #[serde(default)]
    pub building_type: String,
    pub custom_model_id: Option<Uuid>,
    pub position_x: Option<f32>,
    pub position_y: Option<f32>,
    pub position_z: Option<f32>,
}

#[derive(Debug, Serialize)]
pub struct CreateIslandStructureResponse {
    pub structure: IslandStructureDto,
    pub wood_spent: i32,
    pub stone_spent: i32,
    pub island_wood: i32,
    pub island_stone: i32,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePositionRequest {
    pub position_x: f32,
    pub position_y: f32,
    pub position_z: f32,
}

#[derive(Debug, Deserialize)]
pub struct AddIslandDecorRequest {
    pub asset_type: String,
    pub position_x: f32,
    pub position_y: f32,
    pub position_z: f32,
    pub rotation_y: Option<f32>,
    pub scale: Option<f32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateIslandDecorRequest {
    pub position_x: f32,
    pub position_y: f32,
    pub position_z: f32,
    pub rotation_y: Option<f32>,
    pub scale: Option<f32>,
}

#[derive(Debug, Serialize)]
pub struct UpgradeUnitResponse {
    pub unit_id: Uuid,
    pub topic_id: Uuid,
    pub upgrade_level: i32,
    pub wood_spent: i32,
    pub stone_spent: i32,
    pub island_wood: i32,
    pub island_stone: i32,
}

#[derive(Debug, Serialize)]
pub struct PublicReviewQuestionDto {
    pub id: Uuid,
    pub prompt: String,
    pub options: Vec<String>,
    pub is_ai_generated: bool,
}

#[derive(Debug, Serialize)]
pub struct UnitReviewSetResponse {
    pub unit_id: Uuid,
    pub topic_id: Uuid,
    pub unit_title: String,
    pub summary_content: String,
    pub mastery_level: i32,
    pub is_fresh: bool,
    pub ai_provider: String,
    pub questions: Vec<PublicReviewQuestionDto>,
}

#[derive(Debug, Deserialize)]
pub struct ReviewQuery {
    pub fresh: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct SubmitAnswerInput {
    pub question_id: Uuid,
    pub selected_option: i32,
}

#[derive(Debug, Deserialize)]
pub struct SubmitUnitReviewRequest {
    pub answers: Vec<SubmitAnswerInput>,
}

#[derive(Debug, Serialize)]
pub struct QuestionResultDto {
    pub question_id: Uuid,
    pub selected_option: i32,
    pub is_correct: bool,
    pub explanation: String,
}

#[derive(Debug, Serialize)]
pub struct SubmitUnitReviewResponse {
    pub unit_id: Uuid,
    pub topic_id: Uuid,
    pub passed: bool,
    pub score_percent: i32,
    pub correct_count: usize,
    pub total_count: usize,
    pub mastery_level: i32,
    pub next_review_at: Option<DateTime<Utc>>,
    pub next_interval_days: Option<i64>,
    pub fog_cleared: bool,
    pub wood_reward: i32,
    pub stone_reward: i32,
    pub xp_reward: i32,
    pub review_streak: i32,
    pub island_wood: i32,
    pub island_stone: i32,
    pub island_shields: i32,
    pub results: Vec<QuestionResultDto>,
}

#[derive(Debug, Serialize)]
pub struct ClearFogWithShieldResponse {
    pub unit_id: Uuid,
    pub topic_id: Uuid,
    pub shields_remaining: i32,
    pub next_review_at: DateTime<Utc>,
    pub fog_shield_until: DateTime<Utc>,
    pub fog_cleared: bool,
    pub fog_paused: bool,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct MediaAssetRow {
    pub id: Uuid,
    pub uploader_id: Uuid,
    pub media_type: String,
    pub original_filename: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub storage_ref: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MediaAssetDto {
    pub id: Uuid,
    pub media_type: String,
    pub original_filename: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub url: String,
    pub created_at: DateTime<Utc>,
}
