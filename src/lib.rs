pub mod auth;
pub mod chats;
pub mod config;
pub mod db;
pub mod error;
pub mod files;
pub mod messages;
pub mod notifications;
pub mod redis;
pub mod users;
pub mod ws;

use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    auth::JwtService,
    config::Config,
    ws::ConnectionManager,
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: ::redis::aio::ConnectionManager,
    pub jwt: Arc<JwtService>,
    pub ws_manager: Arc<ConnectionManager>,
    pub config: Arc<Config>,
}
