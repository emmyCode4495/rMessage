use axum::{
    extract::{Path, State},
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
        .route("/", get(list_chats))
        .route("/group", post(create_group))
        .route("/dm", post(create_dm))
        .route("/:id", get(get_chat))
}

async fn list_chats(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<Vec<Chat>>> {
    let chats = service::list_user_chats(&state.db, user.id).await?;
    Ok(Json(chats))
}

async fn create_group(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateGroupRequest>,
) -> AppResult<Json<Chat>> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;
    let chat = service::create_group(&state.db, user.id, req).await?;
    Ok(Json(chat))
}

async fn create_dm(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateDmRequest>,
) -> AppResult<Json<Chat>> {
    if req.user_id == user.id {
        return Err(AppError::BadRequest("Cannot create DM with yourself".into()));
    }
    let chat = service::create_or_get_dm(&state.db, user.id, req.user_id).await?;
    Ok(Json(chat))
}

async fn get_chat(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Chat>> {
    let chat = service::get_chat(&state.db, id, user.id).await?;
    Ok(Json(chat))
}
