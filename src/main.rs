use std::net::SocketAddr;
use std::sync::Arc;

use axum::{
    routing::get,
    Router,
};
use tower_http::{
    cors::{Any, CorsLayer},
    services::ServeDir,
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use messaging_backend::{
    auth::JwtService,
    chats, config::Config, db, files, messages, redis, users, ws,
    AppState,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "messaging_backend=debug,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Config
    let config = Config::from_env()?;
    tracing::info!("Starting messaging-backend on {}:{}", config.host, config.port);

    // Database
    let db = db::create_pool(&config.database_url).await?;
    sqlx::migrate!("./migrations").run(&db).await?;
    tracing::info!("Database migrations applied");

    // Redis
    let redis_manager = redis::create_redis_manager(&config.redis_url).await?;
    tracing::info!("Connected to Redis");

    // JWT
    let jwt = Arc::new(JwtService::new(
        config.jwt_secret.clone(),
        config.jwt_access_expiry_secs,
        config.jwt_refresh_expiry_secs,
    ));

    // WebSocket manager + Redis Pub/Sub bridge for multi-instance fan-out
    let ws_manager = Arc::new(ws::ConnectionManager::new());
    ws_manager.start_redis_bridge(config.redis_url.clone());
    tracing::info!("Redis Pub/Sub bridge started");

    // Ensure upload directory exists
    tokio::fs::create_dir_all(&config.upload_dir).await?;

    let state = AppState {
        db,
        redis: redis_manager,
        jwt,
        ws_manager,
        config: Arc::new(config.clone()),
    };

    // CORS
    let cors = if config.cors_origins.iter().any(|o| o == "*") {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any)
    } else {
        let origins: Vec<_> = config
            .cors_origins
            .iter()
            .filter_map(|o| o.parse().ok())
            .collect();
        CorsLayer::new()
            .allow_origin(origins)
            .allow_methods(Any)
            .allow_headers(Any)
    };

    // Routes
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .nest("/api/auth", users::router())
        .nest("/api/users", users::router())
        .nest("/api/chats", chats::router())
        .nest("/api/messages", messages::router())
        .nest("/api/files", files::router())
        .route("/ws", get(ws::ws_handler))
        .nest_service("/uploads", ServeDir::new(&config.upload_dir))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state);

    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    tracing::info!("Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
