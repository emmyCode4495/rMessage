use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Messages the client sends to the server
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Auth { token: String },
    Join { chat_id: Uuid },
    Leave { chat_id: Uuid },
    Message {
        chat_id: Uuid,
        content: String,
        reply_to_id: Option<Uuid>,
    },
    Typing {
        chat_id: Uuid,
        is_typing: bool,
    },
    Read {
        chat_id: Uuid,
        message_id: Uuid,
    },
    Presence {
        status: String, // online | away | dnd | offline
    },
    Ping,
}

/// Messages the server sends to the client
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Ready {
        user_id: Uuid,
    },
    Message {
        id: Uuid,
        chat_id: Uuid,
        sender_id: Uuid,
        content: Option<String>,
        reply_to_id: Option<Uuid>,
        created_at: String,
        sender_username: Option<String>,
    },
    Typing {
        chat_id: Uuid,
        user_id: Uuid,
        is_typing: bool,
    },
    Presence {
        user_id: Uuid,
        status: String,
        last_seen_at: Option<String>,
    },
    Receipt {
        chat_id: Uuid,
        message_id: Uuid,
        user_id: Uuid,
        status: String, // delivered | read
    },
    MemberUpdate {
        chat_id: Uuid,
        user_id: Uuid,
        action: String, // added | removed | role_changed
        role: Option<String>,
    },
    Error {
        code: String,
        message: String,
    },
    Pong,
}
