use std::time::Duration;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use uuid::Uuid;

use super::protocol::{ClientMessage, ServerMessage};
use crate::{
    chats::service as chat_service,
    messages::{models::SendMessageRequest, service as msg_service},
    redis as redis_mod,
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct WsQuery {
    pub token: Option<String>,
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Query(query): Query<WsQuery>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state, query.token))
}

async fn handle_socket(socket: WebSocket, state: AppState, token: Option<String>) {
    let (mut sender, mut receiver) = socket.split();

    // Authenticate
    let claims = match token.as_deref().and_then(|t| state.jwt.verify_access_token(t).ok()) {
        Some(c) => c,
        None => {
            let _ = sender
                .send(Message::Text(
                    serde_json::to_string(&ServerMessage::Error {
                        code: "unauthorized".into(),
                        message: "Valid token required".into(),
                    })
                    .unwrap_or_default()
                    .into(),
                ))
                .await;
            return;
        }
    };

    let user_id = claims.sub;
    let conn_id = Uuid::new_v4();

    // Register local connection
    let mut rx = state.ws_manager.register(user_id, conn_id);

    // Mark online in Redis + broadcast presence
    {
        let mut redis = state.redis.clone();
        if let Err(e) = redis_mod::set_presence(&mut redis, user_id, "online").await {
            tracing::warn!("Failed to set presence: {:?}", e);
        }
        let event = ServerMessage::Presence {
            user_id,
            status: "online".into(),
            last_seen_at: Some(chrono::Utc::now().to_rfc3339()),
        };
        let _ = redis_mod::publish_presence(&mut redis, &event).await;
        // Also update DB
        let _ = sqlx::query(
            "UPDATE users SET status = 'online', last_seen_at = NOW() WHERE id = $1",
        )
        .bind(user_id)
        .execute(&state.db)
        .await;
    }

    // Send ready
    let _ = sender
        .send(Message::Text(
            serde_json::to_string(&ServerMessage::Ready { user_id })
                .unwrap_or_default()
                .into(),
        ))
        .await;

    tracing::info!("WebSocket connected: user={} conn={}", user_id, conn_id);

    // Task: forward broadcast messages to this socket
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            let json = match serde_json::to_string(&msg) {
                Ok(j) => j,
                Err(_) => continue,
            };
            if sender.send(Message::Text(json.into())).await.is_err() {
                break;
            }
        }
    });

    // Task: handle incoming messages from client
    let state_recv = state.clone();
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(text) => {
                    if let Ok(client_msg) = serde_json::from_str::<ClientMessage>(&text) {
                        handle_client_message(&state_recv, user_id, conn_id, client_msg).await;
                    }
                }
                Message::Close(_) => break,
                Message::Ping(data) => {
                    // Axum/tungstenite will usually handle pings; ignore here
                    let _ = data;
                }
                _ => {}
            }
        }
    });

    // Task: presence heartbeat – refresh Redis TTL periodically
    let state_hb = state.clone();
    let mut heartbeat_task = tokio::spawn(async move {
        let interval = Duration::from_secs(redis_mod::heartbeat_interval_secs());
        let mut ticker = tokio::time::interval(interval);
        // Skip the immediate first tick
        ticker.tick().await;
        loop {
            ticker.tick().await;
            let mut redis = state_hb.redis.clone();
            if let Err(e) = redis_mod::set_presence(&mut redis, user_id, "online").await {
                tracing::debug!("Presence heartbeat failed: {:?}", e);
            }
        }
    });

    // Wait until either send or recv finishes
    tokio::select! {
        _ = &mut send_task => {
            recv_task.abort();
            heartbeat_task.abort();
        }
        _ = &mut recv_task => {
            send_task.abort();
            heartbeat_task.abort();
        }
        _ = &mut heartbeat_task => {
            // shouldn't happen
            send_task.abort();
            recv_task.abort();
        }
    }

    // Cleanup
    state.ws_manager.unregister(user_id, conn_id);

    // Only mark offline if this was the last local connection for the user
    if !state.ws_manager.is_online_locally(user_id) {
        let mut redis = state.redis.clone();
        let _ = redis_mod::clear_presence(&mut redis, user_id).await;
        let _ = sqlx::query(
            "UPDATE users SET status = 'offline', last_seen_at = NOW() WHERE id = $1",
        )
        .bind(user_id)
        .execute(&state.db)
        .await;

        let event = ServerMessage::Presence {
            user_id,
            status: "offline".into(),
            last_seen_at: Some(chrono::Utc::now().to_rfc3339()),
        };
        let _ = redis_mod::publish_presence(&mut redis, &event).await;
    }

    tracing::info!("WebSocket disconnected: user={} conn={}", user_id, conn_id);
}

async fn handle_client_message(
    state: &AppState,
    user_id: Uuid,
    _conn_id: Uuid,
    msg: ClientMessage,
) {
    match msg {
        ClientMessage::Join { chat_id } => {
            match chat_service::is_member(&state.db, chat_id, user_id).await {
                Ok(true) => {
                    state.ws_manager.subscribe_to_chat(chat_id, user_id);
                    tracing::debug!("User {} joined chat {}", user_id, chat_id);
                }
                Ok(false) => {
                    state.ws_manager.send_to_user_local(
                        user_id,
                        ServerMessage::Error {
                            code: "forbidden".into(),
                            message: "Not a member of this chat".into(),
                        },
                    );
                }
                Err(e) => {
                    tracing::warn!("Join membership check failed: {:?}", e);
                }
            }
        }
        ClientMessage::Leave { chat_id } => {
            state.ws_manager.unsubscribe_from_chat(chat_id, user_id);
        }
        ClientMessage::Message {
            chat_id,
            content,
            reply_to_id,
        } => {
            match msg_service::send_message(
                &state.db,
                chat_id,
                user_id,
                SendMessageRequest {
                    content: Some(content.clone()),
                    reply_to_id,
                },
            )
            .await
            {
                Ok(saved) => {
                    let event = ServerMessage::Message {
                        id: saved.id,
                        chat_id: saved.chat_id,
                        sender_id: saved.sender_id,
                        content: saved.content,
                        reply_to_id: saved.reply_to_id,
                        created_at: saved.created_at.to_rfc3339(),
                        sender_username: None,
                    };
                    // Fan-out via Redis (all instances, including this one)
                    let mut redis = state.redis.clone();
                    if let Err(e) = redis_mod::publish_to_chat(&mut redis, chat_id, &event).await {
                        tracing::warn!("Redis publish chat failed: {:?}", e);
                        // Fallback local if Redis is down
                        state
                            .ws_manager
                            .broadcast_to_chat_local(chat_id, event, None);
                    }
                }
                Err(e) => {
                    tracing::warn!("Failed to send message via WS: {:?}", e);
                    state.ws_manager.send_to_user_local(
                        user_id,
                        ServerMessage::Error {
                            code: "send_failed".into(),
                            message: e.to_string(),
                        },
                    );
                }
            }
        }
        ClientMessage::Typing { chat_id, is_typing } => {
            if !matches!(
                chat_service::is_member(&state.db, chat_id, user_id).await,
                Ok(true)
            ) {
                return;
            }
            let event = ServerMessage::Typing {
                chat_id,
                user_id,
                is_typing,
            };
            let mut redis = state.redis.clone();
            if redis_mod::publish_to_chat(&mut redis, chat_id, &event).await.is_err() {
                state
                    .ws_manager
                    .broadcast_to_chat_local(chat_id, event, Some(user_id));
            }
        }
        ClientMessage::Read {
            chat_id,
            message_id,
        } => {
            if !matches!(
                chat_service::is_member(&state.db, chat_id, user_id).await,
                Ok(true)
            ) {
                return;
            }
            let _ = msg_service::mark_read(&state.db, chat_id, user_id, message_id).await;

            let event = ServerMessage::Receipt {
                chat_id,
                message_id,
                user_id,
                status: "read".into(),
            };
            let mut redis = state.redis.clone();
            if redis_mod::publish_to_chat(&mut redis, chat_id, &event).await.is_err() {
                state
                    .ws_manager
                    .broadcast_to_chat_local(chat_id, event, Some(user_id));
            }
        }
        ClientMessage::Presence { status } => {
            let status = match status.as_str() {
                "online" | "away" | "dnd" | "offline" => status,
                _ => "online".into(),
            };

            let mut redis = state.redis.clone();
            let _ = redis_mod::set_presence(&mut redis, user_id, &status).await;

            let _ = sqlx::query(
                "UPDATE users SET status = $1, last_seen_at = NOW() WHERE id = $2",
            )
            .bind(&status)
            .bind(user_id)
            .execute(&state.db)
            .await;

            let event = ServerMessage::Presence {
                user_id,
                status,
                last_seen_at: Some(chrono::Utc::now().to_rfc3339()),
            };
            if redis_mod::publish_presence(&mut redis, &event).await.is_err() {
                for uid in state.ws_manager.online_users_local() {
                    if uid != user_id {
                        state.ws_manager.send_to_user_local(uid, event.clone());
                    }
                }
            }
        }
        ClientMessage::Ping => {
            state
                .ws_manager
                .send_to_user_local(user_id, ServerMessage::Pong);
        }
        ClientMessage::Auth { .. } => {
            // Already authenticated via query param
        }
    }
}
