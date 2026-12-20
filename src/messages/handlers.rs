use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use uuid::Uuid;
use validator::Validate;

use super::{models::*, service};
use crate::{
    auth::AuthUser,
    error::{AppError, AppResult},
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/:chat_id", get(list_messages).post(send_message))
        .route("/:chat_id/read/:message_id", post(mark_read))
}

async fn list_messages(
    State(state): State<AppState>,
    user: AuthUser,
    Path(chat_id): Path<Uuid>,
    Query(q): Query<PaginationQuery>,
) -> AppResult<Json<PaginatedMessages>> {
    let limit = q.limit.unwrap_or(50);
    let page = service::get_messages(&state.db, chat_id, user.id, q.before, limit).await?;
    Ok(Json(page))
}

async fn send_message(
    State(state): State<AppState>,
    user: AuthUser,
    Path(chat_id): Path<Uuid>,
    Json(req): Json<SendMessageRequest>,
) -> AppResult<Json<Message>> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    if req.content.as_ref().map(|c| c.trim().is_empty()).unwrap_or(true) {
        return Err(AppError::BadRequest("Message content cannot be empty".into()));
    }

    let msg = service::send_message(&state.db, chat_id, user.id, req).await?;

    // TODO: Publish to Redis / WebSocket fan-out
    // state.ws_manager.broadcast_to_chat(chat_id, ServerEvent::NewMessage(...)).await;

    Ok(Json(msg))
}

async fn mark_read(
    State(state): State<AppState>,
    user: AuthUser,
    Path((chat_id, message_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<serde_json::Value>> {
    service::mark_read(&state.db, chat_id, user.id, message_id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}
