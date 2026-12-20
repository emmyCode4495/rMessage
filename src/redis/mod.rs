use redis::aio::ConnectionManager;
use redis::Client;

pub async fn create_redis_manager(redis_url: &str) -> Result<ConnectionManager, redis::RedisError> {
    let client = Client::open(redis_url)?;
    let manager = ConnectionManager::new(client).await?;
    Ok(manager)
}

/// Helper keys
pub mod keys {
    pub fn user_presence(user_id: &str) -> String {
        format!("presence:{}", user_id)
    }

    pub fn typing(chat_id: &str) -> String {
        format!("typing:{}", chat_id)
    }

    pub fn chat_channel(chat_id: &str) -> String {
        format!("chat:{}", chat_id)
    }

    pub fn user_channel(user_id: &str) -> String {
        format!("user:{}", user_id)
    }

    pub fn presence_channel() -> &'static str {
        "presence"
    }
}
