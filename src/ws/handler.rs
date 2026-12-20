use std::sync::Arc;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use tokio::sync::broadcast;
use uuid::Uuid;

use super::{
    manager::ConnectionManager,
    protocol::{ClientMessage, ServerMessage},
};
use crate::{
    auth::JwtService,
    error::AppError,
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
    let claims = match token.as_deref().and_then(|t| {
        state.jwt.verify_access_token(t).ok()
    }) {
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

    // Register connection
    let mut rx = state.ws_manager.register(user_id, conn_id);

    // Send ready
    let _ = sender
        .send(Message::Text(
            serde_json::to_string(&ServerMessage::Ready { user_id })
                .unwrap_or_default()
                .into(),
        ))
        .await;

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
    let state_clone = state.clone();
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(text) => {
                    if let Ok(client_msg) = serde_json::from_str::<ClientMessage>(&text) {
                        handle_client_message(
                            &state_clone,
                            user_id,
                            conn_id,
                            client_msg,
                        )
                        .await;
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    });

    // Wait until either task finishes
    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    // Cleanup
    state.ws_manager.unregister(user_id, conn_id);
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
            // TODO: verify membership
            state.ws_manager.subscribe_to_chat(chat_id, user_id);
            tracing::debug!("User {} joined chat {}", user_id, chat_id);
        }
        ClientMessage::Leave { chat_id } => {
            state.ws_manager.unsubscribe_from_chat(chat_id, user_id);
        }
        ClientMessage::Message {
            chat_id,
            content,
            reply_to_id,
        } => {
            // Persist + broadcast
            use crate::messages::{models::SendMessageRequest, service as msg_service};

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
                        sender_username: None, // can enrich later
                    };
                    state
                        .ws_manager
                        .broadcast_to_chat(chat_id, event, None);
                }
                Err(e) => {
                    tracing::warn!("Failed to send message via WS: {:?}", e);
                }
            }
        }
        ClientMessage::Typing { chat_id, is_typing } => {
            let event = ServerMessage::Typing {
                chat_id,
                user_id,
                is_typing,
            };
            state
                .ws_manager
                .broadcast_to_chat(chat_id, event, Some(user_id));
        }
        ClientMessage::Read {
            chat_id,
            message_id,
        } => {
            use crate::messages::service as msg_service;
            let _ = msg_service::mark_read(&state.db, chat_id, user_id, message_id).await;

            let event = ServerMessage::Receipt {
                chat_id,
                message_id,
                user_id,
                status: "read".into(),
            };
            state
                .ws_manager
                .broadcast_to_chat(chat_id, event, Some(user_id));
        }
        ClientMessage::Presence { status } => {
            // Update DB + broadcast
            let _ = sqlx::query(
                "UPDATE users SET status = $1, last_seen_at = NOW() WHERE id = $2",
            )
            .bind(&status)
            .bind(user_id)
            .execute(&state.db)
            .await;

            // In a real system we would also publish to Redis presence channel
            let event = ServerMessage::Presence {
                user_id,
                status,
                last_seen_at: Some(chrono::Utc::now().to_rfc3339()),
            };
            // Broadcast to relevant users (friends / shared chats) – simplified
            for uid in state.ws_manager.online_users() {
                if uid != user_id {
                    state.ws_manager.send_to_user(uid, event.clone());
                }
            }
        }
        ClientMessage::Ping => {
            // Pong is handled by the forwarder if we send it
            state.ws_manager.send_to_user(user_id, ServerMessage::Pong);
        }
        ClientMessage::Auth { .. } => {
            // Already authenticated via query param
        }
    }
}
