use axum::{
    extract::State,
    routing::{get, post, put},
    Json, Router,
};
use validator::Validate;

use super::{models::*, service};
use crate::{
    auth::AuthUser,
    error::{AppError, AppResult},
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(me))
        .route("/me", put(update_me))
        .route("/search", get(search_users))
        .route("/{id}", get(get_user))
}

async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> AppResult<Json<AuthResponse>> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;
    let res = service::register(&state.db, &state.jwt, req).await?;
    Ok(Json(res))
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;
    let res = service::login(&state.db, &state.jwt, req).await?;
    Ok(Json(res))
}

async fn me(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<PublicUser>> {
    let u = service::get_by_id(&state.db, user.id).await?;
    Ok(Json(u))
}

async fn update_me(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdateProfileRequest>,
) -> AppResult<Json<PublicUser>> {
    let u = service::update_profile(&state.db, user.id, req).await?;
    Ok(Json(u))
}

#[derive(serde::Deserialize)]
struct SearchQuery {
    q: String,
}

async fn search_users(
    State(state): State<AppState>,
    user: AuthUser,
    axum::extract::Query(params): axum::extract::Query<SearchQuery>,
) -> AppResult<Json<Vec<PublicUser>>> {
    let users = service::search(&state.db, user.id, &params.q).await?;
    Ok(Json(users))
}

async fn get_user(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<uuid::Uuid>,
) -> AppResult<Json<PublicUser>> {
    let u = service::get_by_id(&state.db, id).await?;
    Ok(Json(u))
}
