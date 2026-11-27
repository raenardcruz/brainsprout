use axum::{
    extract::{Path, State},
    Json,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    crypto::{decrypt_secret, encrypt_secret, mask_secret},
    error::AppError,
    middleware::auth::{AdminUser, AuthUser},
    models::settings::{
        AiModel, AppSettingsResponse, AppSettingsRow, CreateAiModelRequest, DiscoveredModel,
        TestGeminiRequest, TestR2Request, UpdateAiModelRequest, UpdateSettingsRequest,
    },
    services::{
        gemini::{discover_models, test_api_key},
        storage::{normalize_r2_public_base_url, test_r2_connection, R2Credentials},
    },
    state::AppState,
};

fn build_settings_response(
    row: AppSettingsRow,
    is_admin: bool,
    has_env_fallback: bool,
) -> AppSettingsResponse {
    let has_db_key = row.gemini_api_key_enc.is_some();
    let has_r2 = row.r2_account_id.as_deref().is_some_and(|s| !s.is_empty())
        && row.r2_bucket_name.as_deref().is_some_and(|s| !s.is_empty())
        && row.r2_access_key_id_enc.is_some()
        && row.r2_secret_access_key_enc.is_some();

    AppSettingsResponse {
        is_admin,
        has_gemini_api_key: has_db_key || has_env_fallback,
        gemini_api_key_hint: row.gemini_api_key_hint,
        using_env_gemini_fallback: !has_db_key && has_env_fallback,
        active_text_model_id: row.active_text_model_id,
        active_image_model_id: row.active_image_model_id,
        image_generation_mode: row.image_generation_mode,
        max_images_per_unit: row.max_images_per_unit,
        image_storage_provider: row.image_storage_provider,
        r2_account_id: row.r2_account_id,
        r2_bucket_name: row.r2_bucket_name,
        has_r2_credentials: has_r2,
        r2_access_key_id_hint: row.r2_access_key_id_hint,
        r2_secret_access_key_hint: row.r2_secret_access_key_hint,
        r2_public_base_url: row.r2_public_base_url,
        updated_at: row.updated_at,
    }
}

pub async fn get_settings(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<AppSettingsResponse>, AppError> {
    let row: AppSettingsRow = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;

    Ok(Json(build_settings_response(
        row,
        auth.is_admin,
        state.config.gemini_api_key_fallback.is_some(),
    )))
}

pub async fn update_settings(
    State(state): State<AppState>,
    AdminUser(auth): AdminUser,
    Json(req): Json<UpdateSettingsRequest>,
) -> Result<Json<AppSettingsResponse>, AppError> {
    let mut row: AppSettingsRow = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;

    if req.clear_gemini_api_key == Some(true) {
        row.gemini_api_key_enc = None;
        row.gemini_api_key_hint = None;
    } else if let Some(raw_key) = req.gemini_api_key.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        row.gemini_api_key_enc = Some(encrypt_secret(raw_key, &state.config.app_encryption_key)?);
        row.gemini_api_key_hint = Some(mask_secret(raw_key));
    }

    if let Some(ref model_id) = req.active_text_model_id {
        ensure_model_exists(&state, model_id, "text").await?;
        row.active_text_model_id = model_id.clone();
    }
    if let Some(ref model_id) = req.active_image_model_id {
        ensure_model_exists(&state, model_id, "image").await?;
        row.active_image_model_id = model_id.clone();
    }
    if let Some(ref mode) = req.image_generation_mode {
        if mode != "auto" && mode != "off" {
            return Err(AppError::BadRequest(
                "image_generation_mode must be 'auto' or 'off'".to_string(),
            ));
        }
        row.image_generation_mode = mode.clone();
    }
    if let Some(max_imgs) = req.max_images_per_unit {
        row.max_images_per_unit = max_imgs.clamp(0, 5);
    }

    if let Some(ref provider) = req.image_storage_provider {
        if provider != "local" && provider != "r2" {
            return Err(AppError::BadRequest(
                "image_storage_provider must be 'local' or 'r2'".to_string(),
            ));
        }
        row.image_storage_provider = provider.clone();
    }

    if let Some(acc) = req.r2_account_id {
        let trimmed = acc.trim().to_string();
        row.r2_account_id = if trimmed.is_empty() { None } else { Some(trimmed) };
    }
    if let Some(bucket) = req.r2_bucket_name {
        let trimmed = bucket.trim().to_string();
        row.r2_bucket_name = if trimmed.is_empty() { None } else { Some(trimmed) };
    }
    if let Some(raw_ak) = req.r2_access_key_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        row.r2_access_key_id_enc = Some(encrypt_secret(raw_ak, &state.config.app_encryption_key)?);
        row.r2_access_key_id_hint = Some(mask_secret(raw_ak));
    }
    if let Some(raw_sk) = req.r2_secret_access_key.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        row.r2_secret_access_key_enc =
            Some(encrypt_secret(raw_sk, &state.config.app_encryption_key)?);
        row.r2_secret_access_key_hint = Some(mask_secret(raw_sk));
    }
    if let Some(pub_url) = req.r2_public_base_url {
        row.r2_public_base_url = normalize_r2_public_base_url(&pub_url);
    }

    if row.image_storage_provider == "r2"
        && (row.r2_account_id.is_none()
            || row.r2_bucket_name.is_none()
            || row.r2_access_key_id_enc.is_none()
            || row.r2_secret_access_key_enc.is_none())
    {
        return Err(AppError::BadRequest(
            "Cloudflare R2 requires Account ID, Bucket Name, Access Key ID, and Secret Access Key."
                .to_string(),
        ));
    }

    let updated: AppSettingsRow = sqlx::query_as(
        r#"
        UPDATE app_settings
        SET gemini_api_key_enc = $1,
            gemini_api_key_hint = $2,
            active_text_model_id = $3,
            active_image_model_id = $4,
            image_generation_mode = $5,
            max_images_per_unit = $6,
            image_storage_provider = $7,
            r2_account_id = $8,
            r2_bucket_name = $9,
            r2_access_key_id_enc = $10,
            r2_access_key_id_hint = $11,
            r2_secret_access_key_enc = $12,
            r2_secret_access_key_hint = $13,
            r2_public_base_url = $14,
            updated_at = NOW()
        WHERE id = 1
        RETURNING *
        "#,
    )
    .bind(&row.gemini_api_key_enc)
    .bind(&row.gemini_api_key_hint)
    .bind(&row.active_text_model_id)
    .bind(&row.active_image_model_id)
    .bind(&row.image_generation_mode)
    .bind(row.max_images_per_unit)
    .bind(&row.image_storage_provider)
    .bind(&row.r2_account_id)
    .bind(&row.r2_bucket_name)
    .bind(&row.r2_access_key_id_enc)
    .bind(&row.r2_access_key_id_hint)
    .bind(&row.r2_secret_access_key_enc)
    .bind(&row.r2_secret_access_key_hint)
    .bind(&row.r2_public_base_url)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(build_settings_response(
        updated,
        auth.is_admin,
        state.config.gemini_api_key_fallback.is_some(),
    )))
}

async fn ensure_model_exists(
    state: &AppState,
    model_id: &str,
    expected_type: &str,
) -> Result<(), AppError> {
    let found: Option<(String,)> =
        sqlx::query_as("SELECT model_type FROM ai_models WHERE model_id = $1")
            .bind(model_id)
            .fetch_optional(&state.pool)
            .await?;

    match found {
        Some((mtype,)) if mtype == expected_type => Ok(()),
        Some((mtype,)) => Err(AppError::BadRequest(format!(
            "Model '{model_id}' is registered as '{mtype}', expected '{expected_type}'"
        ))),
        None => Err(AppError::BadRequest(format!(
            "Model '{model_id}' is not in the Model Manager registry yet"
        ))),
    }
}

pub async fn test_gemini(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Json(req): Json<TestGeminiRequest>,
) -> Result<Json<Value>, AppError> {
    let row: AppSettingsRow = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;

    let api_key = if let Some(candidate) = req.api_key.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        candidate.to_string()
    } else if let Some(enc) = row.gemini_api_key_enc.as_deref() {
        decrypt_secret(enc, &state.config.app_encryption_key)?
    } else if let Some(fallback) = &state.config.gemini_api_key_fallback {
        fallback.clone()
    } else {
        return Err(AppError::BadRequest(
            "Enter or save a Gemini API key first".to_string(),
        ));
    };

    let model = req
        .model_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&row.active_text_model_id);

    let reply = test_api_key(&state.http, &api_key, model).await?;
    Ok(Json(json!({ "ok": true, "model": model, "reply": reply })))
}

pub async fn test_r2(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Json(req): Json<TestR2Request>,
) -> Result<Json<Value>, AppError> {
    let row: AppSettingsRow = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;

    let account_id = req
        .r2_account_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .or(row.r2_account_id)
        .ok_or_else(|| AppError::BadRequest("R2 Account ID is required".to_string()))?;

    let bucket_name = req
        .r2_bucket_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .or(row.r2_bucket_name)
        .ok_or_else(|| AppError::BadRequest("R2 Bucket Name is required".to_string()))?;

    let access_key_id = if let Some(ak) = req.r2_access_key_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        ak.to_string()
    } else if let Some(enc) = row.r2_access_key_id_enc.as_deref() {
        decrypt_secret(enc, &state.config.app_encryption_key)?
    } else {
        return Err(AppError::BadRequest("R2 Access Key ID is required".to_string()));
    };

    let secret_access_key = if let Some(sk) = req.r2_secret_access_key.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        sk.to_string()
    } else if let Some(enc) = row.r2_secret_access_key_enc.as_deref() {
        decrypt_secret(enc, &state.config.app_encryption_key)?
    } else {
        return Err(AppError::BadRequest(
            "R2 Secret Access Key is required".to_string(),
        ));
    };

    let creds = R2Credentials {
        account_id: account_id.clone(),
        bucket_name: bucket_name.clone(),
        access_key_id,
        secret_access_key,
    };

    test_r2_connection(&state.http, &creds).await?;
    Ok(Json(json!({
        "ok": true,
        "message": format!("Connected to R2 bucket '{bucket_name}' cleanly!")
    })))
}

pub async fn list_models(
    State(state): State<AppState>,
    _: AuthUser,
) -> Result<Json<Vec<AiModel>>, AppError> {
    let models: Vec<AiModel> =
        sqlx::query_as("SELECT * FROM ai_models ORDER BY model_type ASC, created_at ASC")
            .fetch_all(&state.pool)
            .await?;
    Ok(Json(models))
}

pub async fn create_model(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Json(req): Json<CreateAiModelRequest>,
) -> Result<Json<AiModel>, AppError> {
    let model_id = req.model_id.trim().to_string();
    let display_name = req.display_name.trim().to_string();
    let model_type = req.model_type.trim().to_lowercase();
    let notes = req.notes.unwrap_or_default().trim().to_string();

    if model_id.is_empty() || display_name.is_empty() {
        return Err(AppError::BadRequest(
            "model_id and display_name are required".to_string(),
        ));
    }
    if model_type != "text" && model_type != "image" {
        return Err(AppError::BadRequest(
            "model_type must be 'text' or 'image'".to_string(),
        ));
    }

    let exists: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM ai_models WHERE model_id = $1")
            .bind(&model_id)
            .fetch_optional(&state.pool)
            .await?;
    if exists.is_some() {
        return Err(AppError::Conflict(format!(
            "Model '{model_id}' already exists"
        )));
    }

    let created: AiModel = sqlx::query_as(
        r#"
        INSERT INTO ai_models (id, model_id, display_name, model_type, notes)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&model_id)
    .bind(&display_name)
    .bind(&model_type)
    .bind(&notes)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(created))
}

pub async fn update_model(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateAiModelRequest>,
) -> Result<Json<AiModel>, AppError> {
    let existing: AiModel = sqlx::query_as("SELECT * FROM ai_models WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Model not found".to_string()))?;

    let model_id = req
        .model_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&existing.model_id)
        .to_string();
    let display_name = req
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&existing.display_name)
        .to_string();
    let model_type = req
        .model_type
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_else(|| existing.model_type.clone());
    let notes = req.notes.unwrap_or(existing.notes);

    if model_type != "text" && model_type != "image" {
        return Err(AppError::BadRequest(
            "model_type must be 'text' or 'image'".to_string(),
        ));
    }

    let updated: AiModel = sqlx::query_as(
        r#"
        UPDATE ai_models
        SET model_id = $2, display_name = $3, model_type = $4, notes = $5
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(&model_id)
    .bind(&display_name)
    .bind(&model_type)
    .bind(&notes)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(updated))
}

pub async fn delete_model(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let target: AiModel = sqlx::query_as("SELECT * FROM ai_models WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Model not found".to_string()))?;

    let settings: AppSettingsRow = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;

    if settings.active_text_model_id == target.model_id
        || settings.active_image_model_id == target.model_id
    {
        return Err(AppError::BadRequest(
            "Cannot delete a model that is currently active. Switch active model first."
                .to_string(),
        ));
    }

    sqlx::query("DELETE FROM ai_models WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;

    Ok(Json(json!({ "ok": true })))
}

pub async fn discover_gemini_models(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
) -> Result<Json<Vec<DiscoveredModel>>, AppError> {
    let row: AppSettingsRow = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;

    let api_key = if let Some(enc) = row.gemini_api_key_enc.as_deref() {
        decrypt_secret(enc, &state.config.app_encryption_key)?
    } else if let Some(fallback) = &state.config.gemini_api_key_fallback {
        fallback.clone()
    } else {
        return Err(AppError::BadRequest(
            "Save a Gemini API key first to discover available models.".to_string(),
        ));
    };

    let existing: Vec<(String,)> = sqlx::query_as("SELECT model_id FROM ai_models")
        .fetch_all(&state.pool)
        .await?;
    let existing_ids: Vec<String> = existing.into_iter().map(|(id,)| id).collect();

    let discovered = discover_models(&state.http, &api_key, &existing_ids).await?;
    Ok(Json(discovered))
}
