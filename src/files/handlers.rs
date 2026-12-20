use axum::{
    extract::{Multipart, State},
    routing::post,
    Json, Router,
};
use serde::Serialize;
use std::path::Path;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    error::{AppError, AppResult},
    AppState,
};

#[derive(Debug, Serialize)]
pub struct UploadResponse {
    pub url: String,
    pub file_name: String,
    pub mime_type: String,
    pub size_bytes: u64,
}

pub fn router() -> Router<AppState> {
    Router::new().route("/upload", post(upload_file))
}

async fn upload_file(
    State(state): State<AppState>,
    _user: AuthUser,
    mut multipart: Multipart,
) -> AppResult<Json<UploadResponse>> {
    let field = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Multipart error: {}", e)))?
        .ok_or(AppError::BadRequest("No file provided".into()))?;

    let file_name = field
        .file_name()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "file".into());

    let content_type = field
        .content_type()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "application/octet-stream".into());

    let data = field
        .bytes()
        .await
        .map_err(|e| AppError::BadRequest(format!("Failed to read file: {}", e)))?;

    if data.len() > state.config.max_upload_size_bytes {
        return Err(AppError::BadRequest(format!(
            "File too large (max {} MB)",
            state.config.max_upload_size_bytes / 1024 / 1024
        )));
    }

    // Ensure upload dir exists
    tokio::fs::create_dir_all(&state.config.upload_dir)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to create upload dir: {}", e)))?;

    let ext = Path::new(&file_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("bin");

    let stored_name = format!("{}.{}", Uuid::new_v4(), ext);
    let path = Path::new(&state.config.upload_dir).join(&stored_name);

    tokio::fs::write(&path, &data)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to write file: {}", e)))?;

    // In production: upload to S3/MinIO and return CDN URL
    let url = format!("/uploads/{}", stored_name);

    Ok(Json(UploadResponse {
        url,
        file_name,
        mime_type: content_type,
        size_bytes: data.len() as u64,
    }))
}
