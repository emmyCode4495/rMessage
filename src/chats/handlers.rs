use axum::{
    extract::{Path, State},
    routing::{delete, get, patch, post, put},
    Json, Router,
};
use uuid::Uuid;
use validator::Validate;

use super::{models::*, service};
use crate::{
    auth::AuthUser,
    error::{AppError, AppResult},
    redis as redis_mod,
    ws::protocol::ServerMessage,
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_chats))
        .route("/group", post(create_group))
        .route("/discover", get(discover_groups))
        .route("/{id}/join", post(join_group))
        .route("/dm", post(create_dm))
        .route("/{id}", get(get_chat))
        .route("/{id}", patch(update_group))
        .route("/{id}/members", get(list_members))
        .route("/{id}/members", post(add_members))
        .route("/{id}/members/{user_id}", delete(remove_member))
        .route("/{id}/members/{user_id}/role", put(change_role))
        .route("/{id}/transfer", post(transfer_ownership))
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

async fn discover_groups(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<Vec<DiscoverableGroup>>> {
    let groups = service::discover_groups(&state.db, user.id).await?;
    Ok(Json(groups))
}

async fn join_group(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    if service::join_group(&state.db, id, user.id).await? {
        let event = ServerMessage::MemberUpdate {
            chat_id: id,
            user_id: user.id,
            action: "added".into(),
            role: Some("member".into()),
        };
        let mut redis = state.redis.clone();
        let _ = redis_mod::publish_to_chat(&mut redis, id, &event).await;
        let _ = redis_mod::publish_to_user(&mut redis, user.id, &event).await;
    }

    Ok(Json(serde_json::json!({ "ok": true })))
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
) -> AppResult<Json<ChatWithMembers>> {
    let chat = service::get_chat_with_members(&state.db, id, user.id).await?;
    Ok(Json(chat))
}

async fn update_group(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateGroupRequest>,
) -> AppResult<Json<Chat>> {
    if let Some(ref name) = req.name {
        if name.trim().is_empty() || name.len() > 100 {
            return Err(AppError::Validation("Invalid group name".into()));
        }
    }
    let chat = service::update_group(&state.db, id, user.id, req).await?;
    Ok(Json(chat))
}

async fn list_members(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<ChatMemberPublic>>> {
    let members = service::list_members(&state.db, id, user.id).await?;
    Ok(Json(members))
}

async fn add_members(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<AddMembersRequest>,
) -> AppResult<Json<Vec<Uuid>>> {
    if req.user_ids.is_empty() {
        return Err(AppError::BadRequest("user_ids required".into()));
    }
    let added = service::add_members(&state.db, id, user.id, &req.user_ids).await?;

    // Notify via Redis (chat channel + personal channel for the added user)
    for uid in &added {
        let event = ServerMessage::MemberUpdate {
            chat_id: id,
            user_id: *uid,
            action: "added".into(),
            role: Some("member".into()),
        };
        let mut redis = state.redis.clone();
        let _ = redis_mod::publish_to_chat(&mut redis, id, &event).await;
        let _ = redis_mod::publish_to_user(&mut redis, *uid, &event).await;
    }

    Ok(Json(added))
}

async fn remove_member(
    State(state): State<AppState>,
    user: AuthUser,
    Path((id, target_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<serde_json::Value>> {
    service::remove_member(&state.db, id, user.id, target_id).await?;

    let event = ServerMessage::MemberUpdate {
        chat_id: id,
        user_id: target_id,
        action: "removed".into(),
        role: None,
    };
    let mut redis = state.redis.clone();
    let _ = redis_mod::publish_to_chat(&mut redis, id, &event).await;
    let _ = redis_mod::publish_to_user(&mut redis, target_id, &event).await;

    // Unsubscribe locally if present
    state.ws_manager.unsubscribe_from_chat(id, target_id);

    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn change_role(
    State(state): State<AppState>,
    user: AuthUser,
    Path((id, target_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<ChangeRoleRequest>,
) -> AppResult<Json<serde_json::Value>> {
    service::change_role(&state.db, id, user.id, target_id, &req.role).await?;

    let event = ServerMessage::MemberUpdate {
        chat_id: id,
        user_id: target_id,
        action: "role_changed".into(),
        role: Some(req.role.clone()),
    };
    let mut redis = state.redis.clone();
    let _ = redis_mod::publish_to_chat(&mut redis, id, &event).await;

    Ok(Json(serde_json::json!({ "ok": true, "role": req.role })))
}

async fn transfer_ownership(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> AppResult<Json<serde_json::Value>> {
    let new_owner_id: Uuid = body
        .get("user_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .ok_or(AppError::BadRequest("user_id required".into()))?;

    service::transfer_ownership(&state.db, id, user.id, new_owner_id).await?;

    let event = ServerMessage::MemberUpdate {
        chat_id: id,
        user_id: new_owner_id,
        action: "role_changed".into(),
        role: Some("owner".into()),
    };
    let mut redis = state.redis.clone();
    let _ = redis_mod::publish_to_chat(&mut redis, id, &event).await;

    Ok(Json(serde_json::json!({ "ok": true })))
}
