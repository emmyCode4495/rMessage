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
        .route("/{chat_id}", get(list_messages).post(send_message))
        .route("/{chat_id}/read/{message_id}", post(mark_read))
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

    // Fan-out to all instances via Redis Pub/Sub
    let event = crate::ws::protocol::ServerMessage::Message {
        id: msg.id,
        chat_id: msg.chat_id,
        sender_id: msg.sender_id,
        content: msg.content.clone(),
        reply_to_id: msg.reply_to_id,
        created_at: msg.created_at.to_rfc3339(),
        sender_username: None,
    };
    let mut redis = state.redis.clone();
    if let Err(e) = crate::redis::publish_to_chat(&mut redis, chat_id, &event).await {
        tracing::warn!("Redis publish after REST send failed: {:?}", e);
        state
            .ws_manager
            .broadcast_to_chat_local(chat_id, event, None);
    }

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
