use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct AiModel {
    pub id: Uuid,
    pub model_id: String,
    pub display_name: String,
    pub model_type: String,
    pub notes: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AppSettingsRow {
    #[allow(dead_code)]
    pub id: i32,
    pub gemini_api_key_enc: Option<String>,
    pub gemini_api_key_hint: Option<String>,
    pub active_text_model_id: String,
    pub active_image_model_id: String,
    pub image_generation_mode: String,
    pub max_images_per_unit: i32,
    pub image_storage_provider: String,
    pub r2_account_id: Option<String>,
    pub r2_bucket_name: Option<String>,
    pub r2_access_key_id_enc: Option<String>,
    pub r2_access_key_id_hint: Option<String>,
    pub r2_secret_access_key_enc: Option<String>,
    pub r2_secret_access_key_hint: Option<String>,
    pub r2_public_base_url: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct AppSettingsResponse {
    pub is_admin: bool,
    pub has_gemini_api_key: bool,
    pub gemini_api_key_hint: Option<String>,
    pub using_env_gemini_fallback: bool,
    pub active_text_model_id: String,
    pub active_image_model_id: String,
    pub image_generation_mode: String,
    pub max_images_per_unit: i32,
    pub image_storage_provider: String,
    pub r2_account_id: Option<String>,
    pub r2_bucket_name: Option<String>,
    pub has_r2_credentials: bool,
    pub r2_access_key_id_hint: Option<String>,
    pub r2_secret_access_key_hint: Option<String>,
    pub r2_public_base_url: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSettingsRequest {
    pub gemini_api_key: Option<String>,
    pub clear_gemini_api_key: Option<bool>,
    pub active_text_model_id: Option<String>,
    pub active_image_model_id: Option<String>,
    pub image_generation_mode: Option<String>,
    pub max_images_per_unit: Option<i32>,
    pub image_storage_provider: Option<String>,
    pub r2_account_id: Option<String>,
    pub r2_bucket_name: Option<String>,
    pub r2_access_key_id: Option<String>,
    pub r2_secret_access_key: Option<String>,
    pub r2_public_base_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TestGeminiRequest {
    pub api_key: Option<String>,
    pub model_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TestR2Request {
    pub r2_account_id: Option<String>,
    pub r2_bucket_name: Option<String>,
    pub r2_access_key_id: Option<String>,
    pub r2_secret_access_key: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateAiModelRequest {
    pub model_id: String,
    pub display_name: String,
    pub model_type: String,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAiModelRequest {
    pub model_id: Option<String>,
    pub display_name: Option<String>,
    pub model_type: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DiscoveredModel {
    pub model_id: String,
    pub display_name: String,
    pub suggested_type: String,
    pub description: String,
    pub already_registered: bool,
}
