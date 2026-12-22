use redis::aio::{ConnectionManager, PubSub};
use redis::{AsyncCommands, Client};
use serde::{de::DeserializeOwned, Serialize};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::ws::protocol::ServerMessage;

pub async fn create_redis_manager(redis_url: &str) -> Result<ConnectionManager, redis::RedisError> {
    let client = Client::open(redis_url)?;
    let manager = ConnectionManager::new(client).await?;
    Ok(manager)
}

/// Open a dedicated pub/sub connection (not multiplexed with the ConnectionManager).
pub async fn create_pubsub(redis_url: &str) -> Result<PubSub, redis::RedisError> {
    let client = Client::open(redis_url)?;
    let conn = client.get_async_pubsub().await?;
    Ok(conn)
}

/// Helper keys
pub mod keys {
    pub fn user_presence(user_id: &uuid::Uuid) -> String {
        format!("presence:{}", user_id)
    }

    pub fn typing(chat_id: &uuid::Uuid) -> String {
        format!("typing:{}", chat_id)
    }

    pub fn chat_channel(chat_id: &uuid::Uuid) -> String {
        format!("chat:{}", chat_id)
    }

    pub fn user_channel(user_id: &uuid::Uuid) -> String {
        format!("user:{}", user_id)
    }

    pub fn presence_channel() -> &'static str {
        "presence"
    }

    /// Pattern used to subscribe to all chat channels on this instance.
    pub fn chat_channel_pattern() -> &'static str {
        "chat:*"
    }

    pub fn user_channel_pattern() -> &'static str {
        "user:*"
    }
}

/// Presence status stored in Redis with a TTL.
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct PresenceRecord {
    pub user_id: Uuid,
    pub status: String,
    pub last_seen_at: String,
}

const PRESENCE_TTL_SECS: u64 = 45;
const HEARTBEAT_INTERVAL_SECS: u64 = 15;

pub fn presence_ttl_secs() -> u64 {
    PRESENCE_TTL_SECS
}

pub fn heartbeat_interval_secs() -> u64 {
    HEARTBEAT_INTERVAL_SECS
}

/// Set / refresh a user's presence key with TTL.
pub async fn set_presence(
    redis: &mut ConnectionManager,
    user_id: Uuid,
    status: &str,
) -> Result<(), redis::RedisError> {
    let key = keys::user_presence(&user_id);
    let record = PresenceRecord {
        user_id,
        status: status.to_string(),
        last_seen_at: chrono::Utc::now().to_rfc3339(),
    };
    let payload = serde_json::to_string(&record).unwrap_or_default();
    redis
        .set_ex::<_, _, ()>(&key, payload, PRESENCE_TTL_SECS)
        .await?;
    Ok(())
}

/// Remove presence key (user went offline).
pub async fn clear_presence(
    redis: &mut ConnectionManager,
    user_id: Uuid,
) -> Result<(), redis::RedisError> {
    let key = keys::user_presence(&user_id);
    redis.del::<_, ()>(&key).await?;
    Ok(())
}

/// Read current presence for a user (if still within TTL).
pub async fn get_presence(
    redis: &mut ConnectionManager,
    user_id: Uuid,
) -> Result<Option<PresenceRecord>, redis::RedisError> {
    let key = keys::user_presence(&user_id);
    let val: Option<String> = redis.get(&key).await?;
    Ok(val.and_then(|s| serde_json::from_str(&s).ok()))
}

/// Publish a ServerMessage to a Redis channel.
pub async fn publish<T: Serialize>(
    redis: &mut ConnectionManager,
    channel: &str,
    msg: &T,
) -> Result<(), redis::RedisError> {
    let payload = serde_json::to_string(msg).map_err(|e| {
        redis::RedisError::from((
            redis::ErrorKind::IoError,
            "serialize",
            e.to_string(),
        ))
    })?;
    redis.publish::<_, _, ()>(channel, payload).await?;
    Ok(())
}

pub async fn publish_to_chat(
    redis: &mut ConnectionManager,
    chat_id: Uuid,
    msg: &ServerMessage,
) -> Result<(), redis::RedisError> {
    publish(redis, &keys::chat_channel(&chat_id), msg).await
}

pub async fn publish_to_user(
    redis: &mut ConnectionManager,
    user_id: Uuid,
    msg: &ServerMessage,
) -> Result<(), redis::RedisError> {
    publish(redis, &keys::user_channel(&user_id), msg).await
}

pub async fn publish_presence(
    redis: &mut ConnectionManager,
    msg: &ServerMessage,
) -> Result<(), redis::RedisError> {
    publish(redis, keys::presence_channel(), msg).await
}

/// Background task: subscribe to Redis channels and forward ServerMessages
/// into the provided mpsc channel so the local ConnectionManager can fan out.
pub async fn start_pubsub_listener(
    redis_url: String,
    tx: mpsc::UnboundedSender<(String, ServerMessage)>,
) {
    loop {
        match run_pubsub_loop(&redis_url, tx.clone()).await {
            Ok(()) => {
                tracing::warn!("Redis Pub/Sub loop ended; reconnecting in 1s");
            }
            Err(e) => {
                tracing::error!("Redis Pub/Sub error: {:?}; reconnecting in 1s", e);
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
}

async fn run_pubsub_loop(
    redis_url: &str,
    tx: mpsc::UnboundedSender<(String, ServerMessage)>,
) -> Result<(), redis::RedisError> {
    let mut pubsub = create_pubsub(redis_url).await?;

    // Subscribe to presence + patterns for chat/user channels
    pubsub.subscribe(keys::presence_channel()).await?;
    pubsub.psubscribe(keys::chat_channel_pattern()).await?;
    pubsub.psubscribe(keys::user_channel_pattern()).await?;

    tracing::info!("Redis Pub/Sub listener started");

    let mut stream = pubsub.on_message();
    use futures_util::StreamExt;

    while let Some(msg) = stream.next().await {
        let channel: String = msg.get_channel_name().to_string();
        let payload: String = match msg.get_payload() {
            Ok(p) => p,
            Err(_) => continue,
        };

        if let Ok(server_msg) = serde_json::from_str::<ServerMessage>(&payload) {
            if tx.send((channel, server_msg)).is_err() {
                // Receiver dropped – shut down this loop
                break;
            }
        }
    }

    Ok(())
}

/// Deserialize helper used by tests / callers that receive raw payloads.
pub fn decode_message<T: DeserializeOwned>(payload: &str) -> Option<T> {
    serde_json::from_str(payload).ok()
}
