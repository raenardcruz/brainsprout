use std::path::PathBuf;

use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HOST};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{crypto::decrypt_secret, error::AppError, models::settings::AppSettingsRow, state::AppState};

type HmacSha256 = Hmac<Sha256>;

#[derive(Clone, Debug)]
pub struct R2Credentials {
    pub account_id: String,
    pub bucket_name: String,
    pub access_key_id: String,
    pub secret_access_key: String,
}

pub fn mime_to_ext(mime: &str) -> &'static str {
    let lower = mime.to_ascii_lowercase();
    if lower.contains("png") {
        "png"
    } else if lower.contains("webp") {
        "webp"
    } else {
        "jpg"
    }
}

pub fn ext_to_mime(key: &str) -> &'static str {
    let lower = key.to_ascii_lowercase();
    if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else if lower.ends_with(".svg") {
        "image/svg+xml"
    } else if lower.ends_with(".mp3") {
        "audio/mpeg"
    } else if lower.ends_with(".wav") {
        "audio/wav"
    } else if lower.ends_with(".ogg") {
        "audio/ogg"
    } else if lower.ends_with(".m4a") {
        "audio/mp4"
    } else if lower.ends_with(".mp4") {
        "video/mp4"
    } else if lower.ends_with(".webm") {
        "video/webm"
    } else if lower.ends_with(".mov") {
        "video/quicktime"
    } else if lower.ends_with(".glb") {
        "model/gltf-binary"
    } else if lower.ends_with(".gltf") {
        "model/gltf+json"
    } else {
        "image/jpeg"
    }
}

pub fn resolve_r2_credentials(
    settings: &AppSettingsRow,
    encryption_key: &str,
) -> Result<Option<R2Credentials>, AppError> {
    let account_id = settings.r2_account_id.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let bucket_name = settings.r2_bucket_name.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let access_enc = settings.r2_access_key_id_enc.as_deref();
    let secret_enc = settings.r2_secret_access_key_enc.as_deref();

    match (account_id, bucket_name, access_enc, secret_enc) {
        (Some(acc), Some(bucket), Some(ak), Some(sk)) => {
            let access_key_id = decrypt_secret(ak, encryption_key)?;
            let secret_access_key = decrypt_secret(sk, encryption_key)?;
            Ok(Some(R2Credentials {
                account_id: acc.to_string(),
                bucket_name: bucket.to_string(),
                access_key_id,
                secret_access_key,
            }))
        }
        _ => Ok(None),
    }
}

pub struct SignedR2Headers {
    pub authorization: String,
    pub amz_date: String,
    pub payload_sha256: String,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

#[allow(clippy::too_many_arguments)]
pub fn sign_r2_request(
    method: &str,
    host: &str,
    canonical_uri: &str,
    canonical_query: &str,
    payload: &[u8],
    content_type: Option<&str>,
    access_key_id: &str,
    secret_access_key: &str,
    now: DateTime<Utc>,
) -> SignedR2Headers {
    let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
    let date_stamp = now.format("%Y%m%d").to_string();
    let payload_sha256 = sha256_hex(payload);

    let (canonical_headers, signed_headers) = if let Some(ct) = content_type {
        (
            format!(
                "content-type:{ct}\nhost:{host}\nx-amz-content-sha256:{payload_sha256}\nx-amz-date:{amz_date}\n"
            ),
            "content-type;host;x-amz-content-sha256;x-amz-date",
        )
    } else {
        (
            format!(
                "host:{host}\nx-amz-content-sha256:{payload_sha256}\nx-amz-date:{amz_date}\n"
            ),
            "host;x-amz-content-sha256;x-amz-date",
        )
    };

    let canonical_request = format!(
        "{method}\n{canonical_uri}\n{canonical_query}\n{canonical_headers}\n{signed_headers}\n{payload_sha256}"
    );

    let credential_scope = format!("{date_stamp}/auto/s3/aws4_request");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{credential_scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );

    let k_date = hmac_sha256(
        format!("AWS4{secret_access_key}").as_bytes(),
        date_stamp.as_bytes(),
    );
    let k_region = hmac_sha256(&k_date, b"auto");
    let k_service = hmac_sha256(&k_region, b"s3");
    let k_signing = hmac_sha256(&k_service, b"aws4_request");
    let signature = hex::encode(hmac_sha256(&k_signing, string_to_sign.as_bytes()));

    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={access_key_id}/{credential_scope}, SignedHeaders={signed_headers}, Signature={signature}"
    );

    SignedR2Headers {
        authorization,
        amz_date,
        payload_sha256,
    }
}

pub fn normalize_r2_public_base_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        Some(trimmed.to_string())
    } else {
        Some(format!("https://{trimmed}"))
    }
}

pub fn build_r2_public_or_proxy_url(public_base_url: Option<&str>, object_key: &str) -> String {
    let clean_key = object_key.trim_start_matches('/');
    if let Some(base) = public_base_url.and_then(normalize_r2_public_base_url) {
        format!("{base}/{clean_key}")
    } else {
        format!("/api/assets/r2/{clean_key}")
    }
}

/// Extracts the canonical R2 object key (`levels/...`, `media/...`, `models/...`) from stored DB references:
/// - `r2:levels/123.png` (new canonical format)
/// - `/api/assets/r2/levels/123.png` (legacy proxy URL)
/// - `https://old.r2.dev/levels/123.png` (legacy full R2 public URL)
///
/// Returns `None` for local disk URLs (`/api/assets/levels/123.png`, `/api/assets/media/...`).
pub fn extract_r2_object_key(stored_ref: &str) -> Option<&str> {
    if let Some(key) = stored_ref.strip_prefix("r2:") {
        return Some(key.trim_start_matches('/'));
    }
    if let Some(key) = stored_ref.strip_prefix("/api/assets/r2/") {
        return Some(key.trim_start_matches('/'));
    }
    if stored_ref.starts_with("http://") || stored_ref.starts_with("https://") {
        for prefix in ["/levels/", "/media/", "/models/"] {
            if let Some(idx) = stored_ref.find(prefix) {
                return Some(&stored_ref[idx + 1..]);
            }
        }
    }
    None
}

/// Resolves a stored `levels.image_url` value against the current `r2_public_base_url` setting.
pub fn resolve_stored_image_url(stored_ref: &str, r2_public_base_url: Option<&str>) -> String {
    if let Some(object_key) = extract_r2_object_key(stored_ref) {
        build_r2_public_or_proxy_url(r2_public_base_url, object_key)
    } else {
        stored_ref.to_string()
    }
}

pub async fn test_r2_connection(
    http: &reqwest::Client,
    creds: &R2Credentials,
) -> Result<(), AppError> {
    let host = format!("{}.r2.cloudflarestorage.com", creds.account_id);
    let canonical_uri = format!("/{}", creds.bucket_name);
    let canonical_query = "list-type=2&max-keys=1";
    let signed = sign_r2_request(
        "GET",
        &host,
        &canonical_uri,
        canonical_query,
        b"",
        None,
        &creds.access_key_id,
        &creds.secret_access_key,
        Utc::now(),
    );

    let url = format!("https://{host}{canonical_uri}?{canonical_query}");
    let resp = http
        .get(&url)
        .header(HOST, &host)
        .header("x-amz-date", &signed.amz_date)
        .header("x-amz-content-sha256", &signed.payload_sha256)
        .header(AUTHORIZATION, &signed.authorization)
        .send()
        .await
        .map_err(|e| AppError::ExternalApi(format!("Failed to reach Cloudflare R2: {e}")))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(AppError::ExternalApi(format!(
            "Cloudflare R2 returned {status}: {}",
            body.chars().take(280).collect::<String>()
        )));
    }

    Ok(())
}

pub async fn save_level_image(
    state: &AppState,
    level_id: Uuid,
    bytes: &[u8],
    mime_type: &str,
) -> Result<String, AppError> {
    let settings: AppSettingsRow = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;

    let ext = mime_to_ext(mime_type);
    let filename = format!("{level_id}.{ext}");

    if settings.image_storage_provider == "r2" {
        if let Some(creds) = resolve_r2_credentials(&settings, &state.config.app_encryption_key)? {
            let object_key = format!("levels/{filename}");
            let host = format!("{}.r2.cloudflarestorage.com", creds.account_id);
            let canonical_uri = format!("/{}/{}", creds.bucket_name, object_key);
            let signed = sign_r2_request(
                "PUT",
                &host,
                &canonical_uri,
                "",
                bytes,
                Some(mime_type),
                &creds.access_key_id,
                &creds.secret_access_key,
                Utc::now(),
            );

            let url = format!("https://{host}{canonical_uri}");
            let resp = state
                .http
                .put(&url)
                .header(HOST, &host)
                .header(CONTENT_TYPE, mime_type)
                .header("Cache-Control", "public, max-age=31536000, immutable")
                .header("x-amz-date", &signed.amz_date)
                .header("x-amz-content-sha256", &signed.payload_sha256)
                .header(AUTHORIZATION, &signed.authorization)
                .body(bytes.to_vec())
                .send()
                .await
                .map_err(|e| AppError::ExternalApi(format!("R2 upload error: {e}")))?;

            if !resp.status().is_success() {
                let status = resp.status();
                let err_body = resp.text().await.unwrap_or_default();
                return Err(AppError::ExternalApi(format!(
                    "R2 upload failed ({status}): {}",
                    err_body.chars().take(240).collect::<String>()
                )));
            }

            return Ok(format!("r2:{object_key}"));
        }
        tracing::warn!("R2 selected as provider, but credentials are incomplete; falling back to local disk");
    }

    tokio::fs::create_dir_all(&state.config.images_dir)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to create images dir: {e}")))?;
    let path = PathBuf::from(&state.config.images_dir).join(&filename);
    tokio::fs::write(&path, bytes)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to write cached image: {e}")))?;

    Ok(format!("/api/assets/levels/{filename}"))
}

/// Generic asset upload helper for `media/image`, `media/audio`, `media/video`, and `models`.
/// Uses R2 when configured (`image_storage_provider == "r2"`), otherwise stores under `config.storage_dir`.
pub async fn save_stored_asset(
    state: &AppState,
    folder: &str,
    filename: &str,
    bytes: &[u8],
    mime_type: &str,
) -> Result<String, AppError> {
    let settings: AppSettingsRow = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;

    let clean_folder = folder.trim_matches('/');
    let clean_filename = filename.trim_matches('/');
    let object_key = format!("{clean_folder}/{clean_filename}");

    if settings.image_storage_provider == "r2" {
        if let Some(creds) = resolve_r2_credentials(&settings, &state.config.app_encryption_key)? {
            let host = format!("{}.r2.cloudflarestorage.com", creds.account_id);
            let canonical_uri = format!("/{}/{}", creds.bucket_name, object_key);
            let signed = sign_r2_request(
                "PUT",
                &host,
                &canonical_uri,
                "",
                bytes,
                Some(mime_type),
                &creds.access_key_id,
                &creds.secret_access_key,
                Utc::now(),
            );

            let url = format!("https://{host}{canonical_uri}");
            let resp = state
                .http
                .put(&url)
                .header(HOST, &host)
                .header(CONTENT_TYPE, mime_type)
                .header("Cache-Control", "public, max-age=31536000, immutable")
                .header("x-amz-date", &signed.amz_date)
                .header("x-amz-content-sha256", &signed.payload_sha256)
                .header(AUTHORIZATION, &signed.authorization)
                .body(bytes.to_vec())
                .send()
                .await
                .map_err(|e| AppError::ExternalApi(format!("R2 upload error: {e}")))?;

            if !resp.status().is_success() {
                let status = resp.status();
                let err_body = resp.text().await.unwrap_or_default();
                return Err(AppError::ExternalApi(format!(
                    "R2 upload failed ({status}): {}",
                    err_body.chars().take(240).collect::<String>()
                )));
            }

            return Ok(format!("r2:{object_key}"));
        }
        tracing::warn!("R2 selected as provider, but credentials are incomplete; falling back to local disk");
    }

    let dir = PathBuf::from(&state.config.storage_dir).join(clean_folder);
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to create storage dir: {e}")))?;
    let path = dir.join(clean_filename);
    tokio::fs::write(&path, bytes)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to write stored asset: {e}")))?;

    Ok(format!("/api/assets/{object_key}"))
}

pub async fn get_r2_object_range(
    state: &AppState,
    object_key: &str,
    range_header: Option<&str>,
) -> Result<(u16, Vec<u8>, String, Option<String>), AppError> {
    let settings: AppSettingsRow = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;
    let creds = resolve_r2_credentials(&settings, &state.config.app_encryption_key)?
        .ok_or_else(|| AppError::NotFound("Cloudflare R2 is not configured".to_string()))?;

    let clean_key = object_key.trim_start_matches('/');
    let host = format!("{}.r2.cloudflarestorage.com", creds.account_id);
    let canonical_uri = format!("/{}/{}", creds.bucket_name, clean_key);
    let signed = sign_r2_request(
        "GET",
        &host,
        &canonical_uri,
        "",
        b"",
        None,
        &creds.access_key_id,
        &creds.secret_access_key,
        Utc::now(),
    );

    let url = format!("https://{host}{canonical_uri}");
    let mut req = state
        .http
        .get(&url)
        .header(HOST, &host)
        .header("x-amz-date", &signed.amz_date)
        .header("x-amz-content-sha256", &signed.payload_sha256)
        .header(AUTHORIZATION, &signed.authorization);

    if let Some(r) = range_header {
        req = req.header("Range", r);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| AppError::ExternalApi(format!("Failed to fetch R2 asset: {e}")))?;

    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(AppError::NotFound("Asset not found".to_string()));
    }
    if !resp.status().is_success() && resp.status() != reqwest::StatusCode::PARTIAL_CONTENT {
        return Err(AppError::ExternalApi(format!(
            "R2 asset fetch failed with {}",
            resp.status()
        )));
    }

    let status_code = resp.status().as_u16();
    let content_range = resp
        .headers()
        .get("content-range")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let content_type = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_else(|| ext_to_mime(clean_key))
        .to_string();

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| AppError::ExternalApi(format!("Failed reading R2 asset bytes: {e}")))?
        .to_vec();

    Ok((status_code, bytes, content_type, content_range))
}

pub async fn get_r2_object(state: &AppState, object_key: &str) -> Result<(Vec<u8>, String), AppError> {
    let settings: AppSettingsRow = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;
    let creds = resolve_r2_credentials(&settings, &state.config.app_encryption_key)?
        .ok_or_else(|| AppError::NotFound("Cloudflare R2 is not configured".to_string()))?;

    let clean_key = object_key.trim_start_matches('/');
    let host = format!("{}.r2.cloudflarestorage.com", creds.account_id);
    let canonical_uri = format!("/{}/{}", creds.bucket_name, clean_key);
    let signed = sign_r2_request(
        "GET",
        &host,
        &canonical_uri,
        "",
        b"",
        None,
        &creds.access_key_id,
        &creds.secret_access_key,
        Utc::now(),
    );

    let url = format!("https://{host}{canonical_uri}");
    let resp = state
        .http
        .get(&url)
        .header(HOST, &host)
        .header("x-amz-date", &signed.amz_date)
        .header("x-amz-content-sha256", &signed.payload_sha256)
        .header(AUTHORIZATION, &signed.authorization)
        .send()
        .await
        .map_err(|e| AppError::ExternalApi(format!("Failed to fetch R2 asset: {e}")))?;

    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(AppError::NotFound("Image asset not found".to_string()));
    }
    if !resp.status().is_success() {
        return Err(AppError::ExternalApi(format!(
            "R2 asset fetch failed with {}",
            resp.status()
        )));
    }

    let content_type = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_else(|| ext_to_mime(clean_key))
        .to_string();

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| AppError::ExternalApi(format!("Failed reading R2 asset bytes: {e}")))?
        .to_vec();

    Ok((bytes, content_type))
}

pub async fn delete_stored_image_best_effort(state: &AppState, image_url: &str) {
    if let Some(filename) = image_url.strip_prefix("/api/assets/levels/") {
        let path = PathBuf::from(&state.config.images_dir).join(filename);
        let _ = tokio::fs::remove_file(path).await;
    } else if let Some(rel) = image_url.strip_prefix("/api/assets/") {
        let path = PathBuf::from(&state.config.storage_dir).join(rel);
        let _ = tokio::fs::remove_file(path).await;
    } else if let Some(object_key) = extract_r2_object_key(image_url) {
        if let Ok(settings) =
            sqlx::query_as::<_, AppSettingsRow>("SELECT * FROM app_settings WHERE id = 1")
                .fetch_one(&state.pool)
                .await
        {
            if let Ok(Some(creds)) =
                resolve_r2_credentials(&settings, &state.config.app_encryption_key)
            {
                let host = format!("{}.r2.cloudflarestorage.com", creds.account_id);
                let canonical_uri = format!("/{}/{}", creds.bucket_name, object_key);
                let signed = sign_r2_request(
                    "DELETE",
                    &host,
                    &canonical_uri,
                    "",
                    b"",
                    None,
                    &creds.access_key_id,
                    &creds.secret_access_key,
                    Utc::now(),
                );
                let url = format!("https://{host}{canonical_uri}");
                let _ = state
                    .http
                    .delete(&url)
                    .header(HOST, &host)
                    .header("x-amz-date", &signed.amz_date)
                    .header("x-amz-content-sha256", &signed.payload_sha256)
                    .header(AUTHORIZATION, &signed.authorization)
                    .send()
                    .await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn r2_sigv4_produces_deterministic_signature() {
        let fixed_time = Utc.with_ymd_and_hms(2026, 11, 27, 10, 0, 0).unwrap();
        let signed = sign_r2_request(
            "PUT",
            "acc123.r2.cloudflarestorage.com",
            "/my-bucket/levels/test.png",
            "",
            b"hello-image",
            Some("image/png"),
            "AKIAEXAMPLE",
            "SECRETEXAMPLE",
            fixed_time,
        );
        assert_eq!(signed.amz_date, "20261127T100000Z");
        assert!(signed
            .authorization
            .starts_with("AWS4-HMAC-SHA256 Credential=AKIAEXAMPLE/20261127/auto/s3/aws4_request"));
        assert!(signed
            .authorization
            .contains("SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date"));
    }

    #[test]
    fn r2_url_builder_prefers_public_base_else_proxy() {
        assert_eq!(
            build_r2_public_or_proxy_url(Some("https://cdn.example.com/"), "levels/123.png"),
            "https://cdn.example.com/levels/123.png"
        );
        assert_eq!(
            build_r2_public_or_proxy_url(Some("r2.raenardcruz.com"), "levels/123.jpg"),
            "https://r2.raenardcruz.com/levels/123.jpg"
        );
        assert_eq!(
            build_r2_public_or_proxy_url(None, "levels/123.png"),
            "/api/assets/r2/levels/123.png"
        );
    }

    #[test]
    fn resolve_stored_image_url_updates_legacy_and_canonical_r2_refs() {
        let new_base = Some("https://new-cdn.example.com/");
        assert_eq!(
            resolve_stored_image_url("r2:levels/a.png", new_base),
            "https://new-cdn.example.com/levels/a.png"
        );
        assert_eq!(
            resolve_stored_image_url("/api/assets/r2/levels/a.png", new_base),
            "https://new-cdn.example.com/levels/a.png"
        );
        assert_eq!(
            resolve_stored_image_url("https://old.r2.dev/levels/a.png", new_base),
            "https://new-cdn.example.com/levels/a.png"
        );
        assert_eq!(
            resolve_stored_image_url("https://old.r2.dev/levels/a.png", None),
            "/api/assets/r2/levels/a.png"
        );
        // Local disk images stay unchanged
        assert_eq!(
            resolve_stored_image_url("/api/assets/levels/a.png", new_base),
            "/api/assets/levels/a.png"
        );
    }
}
