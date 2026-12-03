use std::path::PathBuf;

use axum::{
    body::Body,
    extract::{Multipart, Path, State},
    http::{header, HeaderMap, StatusCode},
    response::Response,
    Json,
};
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::AuthUser,
    models::island::{MediaAssetDto, MediaAssetRow},
    services::storage::{
        delete_stored_image_best_effort, ext_to_mime, resolve_stored_image_url, save_stored_asset,
    },
    state::AppState,
};

const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
const MAX_AUDIO_BYTES: usize = 25 * 1024 * 1024;
const MAX_VIDEO_BYTES: usize = 100 * 1024 * 1024;

fn classify_media(filename: &str, mime_hint: &str) -> Option<(&'static str, &'static str, &'static str, usize)> {
    let lower_name = filename.to_ascii_lowercase();
    let lower_mime = mime_hint.to_ascii_lowercase();

    if lower_mime.starts_with("image/")
        || lower_name.ends_with(".png")
        || lower_name.ends_with(".jpg")
        || lower_name.ends_with(".jpeg")
        || lower_name.ends_with(".webp")
        || lower_name.ends_with(".gif")
        || lower_name.ends_with(".svg")
    {
        let (ext, mime) = if lower_name.ends_with(".png") || lower_mime.contains("png") {
            ("png", "image/png")
        } else if lower_name.ends_with(".webp") || lower_mime.contains("webp") {
            ("webp", "image/webp")
        } else if lower_name.ends_with(".gif") || lower_mime.contains("gif") {
            ("gif", "image/gif")
        } else if lower_name.ends_with(".svg") || lower_mime.contains("svg") {
            ("svg", "image/svg+xml")
        } else {
            ("jpg", "image/jpeg")
        };
        return Some(("image", ext, mime, MAX_IMAGE_BYTES));
    }

    if lower_mime.starts_with("audio/")
        || lower_name.ends_with(".mp3")
        || lower_name.ends_with(".wav")
        || lower_name.ends_with(".ogg")
        || lower_name.ends_with(".m4a")
    {
        let (ext, mime) = if lower_name.ends_with(".wav") || lower_mime.contains("wav") {
            ("wav", "audio/wav")
        } else if lower_name.ends_with(".ogg") || lower_mime.contains("ogg") {
            ("ogg", "audio/ogg")
        } else if lower_name.ends_with(".m4a") || lower_mime.contains("mp4") || lower_mime.contains("m4a") {
            ("m4a", "audio/mp4")
        } else {
            ("mp3", "audio/mpeg")
        };
        return Some(("audio", ext, mime, MAX_AUDIO_BYTES));
    }

    if lower_mime.starts_with("video/")
        || lower_name.ends_with(".mp4")
        || lower_name.ends_with(".webm")
        || lower_name.ends_with(".mov")
    {
        let (ext, mime) = if lower_name.ends_with(".webm") || lower_mime.contains("webm") {
            ("webm", "video/webm")
        } else if lower_name.ends_with(".mov") || lower_mime.contains("quicktime") {
            ("mov", "video/quicktime")
        } else {
            ("mp4", "video/mp4")
        };
        return Some(("video", ext, mime, MAX_VIDEO_BYTES));
    }

    None
}

async fn get_r2_base(state: &AppState) -> Option<String> {
    sqlx::query_scalar::<_, Option<String>>("SELECT r2_public_base_url FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await
        .ok()
        .flatten()
}

pub async fn upload_media(
    State(state): State<AppState>,
    auth: AuthUser,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<MediaAssetDto>), AppError> {
    let mut original_filename: Option<String> = None;
    let mut content_type: Option<String> = None;
    let mut file_bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Invalid multipart upload: {e}")))?
    {
        if field.name() == Some("file") {
            original_filename = field.file_name().map(|s| s.to_string());
            content_type = field.content_type().map(|s| s.to_string());
            let bytes = field
                .bytes()
                .await
                .map_err(|e| AppError::BadRequest(format!("Failed reading uploaded file: {e}")))?;
            file_bytes = Some(bytes.to_vec());
            break;
        }
    }

    let raw_bytes =
        file_bytes.ok_or_else(|| AppError::BadRequest("Missing 'file' upload field".to_string()))?;
    if raw_bytes.is_empty() {
        return Err(AppError::BadRequest("Uploaded file is empty".to_string()));
    }

    let orig_name = original_filename
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "upload.bin".to_string());
    let mime_hint = content_type.as_deref().unwrap_or("");

    let (media_type, ext, canonical_mime, max_bytes) = classify_media(&orig_name, mime_hint)
        .ok_or_else(|| {
            AppError::BadRequest(
                "Unsupported file format. Upload PNG/JPG/WebP/GIF/SVG images, MP3/WAV/OGG/M4A audio, or MP4/WebM/MOV video."
                    .to_string(),
            )
        })?;

    if raw_bytes.len() > max_bytes {
        let mb = max_bytes / (1024 * 1024);
        return Err(AppError::BadRequest(format!(
            "{media_type} upload exceeds the {mb} MB limit"
        )));
    }

    let asset_id = Uuid::new_v4();
    let filename = format!("{asset_id}.{ext}");
    let folder = format!("media/{media_type}");
    let storage_ref = save_stored_asset(&state, &folder, &filename, &raw_bytes, canonical_mime).await?;
    let size_bytes = raw_bytes.len() as i64;

    let row: MediaAssetRow = sqlx::query_as(
        r#"
        INSERT INTO media_assets (
            id, uploader_id, media_type, original_filename, mime_type, size_bytes, storage_ref
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING *
        "#,
    )
    .bind(asset_id)
    .bind(auth.id)
    .bind(media_type)
    .bind(&orig_name)
    .bind(canonical_mime)
    .bind(size_bytes)
    .bind(&storage_ref)
    .fetch_one(&state.pool)
    .await?;

    let r2_base = get_r2_base(&state).await;
    let url = resolve_stored_image_url(&row.storage_ref, r2_base.as_deref());

    Ok((
        StatusCode::CREATED,
        Json(MediaAssetDto {
            id: row.id,
            media_type: row.media_type,
            original_filename: row.original_filename,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            url,
            created_at: row.created_at,
        }),
    ))
}

pub async fn list_my_media(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<MediaAssetDto>>, AppError> {
    let rows: Vec<MediaAssetRow> = sqlx::query_as(
        "SELECT * FROM media_assets WHERE uploader_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;

    let r2_base = get_r2_base(&state).await;
    let dtos = rows
        .into_iter()
        .map(|row| MediaAssetDto {
            id: row.id,
            media_type: row.media_type,
            original_filename: row.original_filename,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            url: resolve_stored_image_url(&row.storage_ref, r2_base.as_deref()),
            created_at: row.created_at,
        })
        .collect();

    Ok(Json(dtos))
}

pub async fn delete_media(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(asset_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let row: MediaAssetRow = sqlx::query_as("SELECT * FROM media_assets WHERE id = $1")
        .bind(asset_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Media asset not found".to_string()))?;

    if row.uploader_id != auth.id && !auth.is_admin {
        return Err(AppError::Forbidden(
            "Only the uploader or an admin can delete this asset".to_string(),
        ));
    }

    sqlx::query("DELETE FROM media_assets WHERE id = $1")
        .bind(asset_id)
        .execute(&state.pool)
        .await?;

    delete_stored_image_best_effort(&state, &row.storage_ref).await;
    Ok(StatusCode::NO_CONTENT)
}

fn parse_byte_range(range_hdr: &str, total_len: u64) -> Option<(u64, u64)> {
    let spec = range_hdr.strip_prefix("bytes=")?.split(',').next()?.trim();
    let (start_s, end_s) = spec.split_once('-')?;
    if start_s.is_empty() {
        let suffix_len: u64 = end_s.parse().ok()?;
        if suffix_len == 0 || total_len == 0 {
            return None;
        }
        let start = total_len.saturating_sub(suffix_len);
        return Some((start, total_len - 1));
    }
    let start: u64 = start_s.parse().ok()?;
    if start >= total_len {
        return None;
    }
    let end: u64 = if end_s.is_empty() {
        total_len - 1
    } else {
        end_s.parse::<u64>().ok()?.min(total_len - 1)
    };
    if end < start {
        return None;
    }
    Some((start, end))
}

pub async fn serve_local_media(
    State(state): State<AppState>,
    Path(rel_path): Path<String>,
    headers: HeaderMap,
) -> Result<Response<Body>, AppError> {
    let clean = rel_path.trim_start_matches('/');
    if clean.is_empty() || clean.contains("..") || clean.contains('\\') {
        return Err(AppError::BadRequest("Invalid media path".to_string()));
    }

    let full_path = PathBuf::from(&state.config.storage_dir)
        .join("media")
        .join(clean);

    let mut file = tokio::fs::File::open(&full_path)
        .await
        .map_err(|_| AppError::NotFound("Media file not found".to_string()))?;

    let meta = file
        .metadata()
        .await
        .map_err(|e| AppError::Internal(format!("Metadata error: {e}")))?;
    let total_len = meta.len();
    let content_type = ext_to_mime(clean);

    if let Some(range_val) = headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        if let Some((start, end)) = parse_byte_range(range_val, total_len) {
            let chunk_len = (end - start + 1) as usize;
            file.seek(std::io::SeekFrom::Start(start))
                .await
                .map_err(|e| AppError::Internal(format!("Seek error: {e}")))?;
            let mut buf = vec![0u8; chunk_len];
            file.read_exact(&mut buf)
                .await
                .map_err(|e| AppError::Internal(format!("Read error: {e}")))?;

            return Ok(Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_TYPE, content_type)
                .header(header::ACCEPT_RANGES, "bytes")
                .header(
                    header::CONTENT_RANGE,
                    format!("bytes {start}-{end}/{total_len}"),
                )
                .header(header::CONTENT_LENGTH, chunk_len.to_string())
                .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
                .body(Body::from(buf))
                .unwrap());
        }
    }

    let mut all_bytes = Vec::with_capacity(total_len as usize);
    file.read_to_end(&mut all_bytes)
        .await
        .map_err(|e| AppError::Internal(format!("Read error: {e}")))?;

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, total_len.to_string())
        .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
        .body(Body::from(all_bytes))
        .unwrap())
}
