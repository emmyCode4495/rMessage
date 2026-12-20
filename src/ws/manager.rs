use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use dashmap::DashMap;
use tokio::sync::broadcast;
use uuid::Uuid;

use super::protocol::ServerMessage;

/// Manages all active WebSocket connections.
/// One user can have multiple connections (multiple tabs/devices).
#[derive(Clone, Default)]
pub struct ConnectionManager {
    /// user_id -> set of connection ids
    user_connections: Arc<DashMap<Uuid, HashSet<Uuid>>>,
    /// connection_id -> sender
    connections: Arc<DashMap<Uuid, broadcast::Sender<ServerMessage>>>,
    /// chat_id -> set of user_ids currently "joined" (subscribed)
    chat_subscribers: Arc<DashMap<Uuid, HashSet<Uuid>>>,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&self, user_id: Uuid, conn_id: Uuid) -> broadcast::Receiver<ServerMessage> {
        let (tx, rx) = broadcast::channel(64);

        self.connections.insert(conn_id, tx);
        self.user_connections
            .entry(user_id)
            .or_default()
            .insert(conn_id);

        rx
    }

    pub fn unregister(&self, user_id: Uuid, conn_id: Uuid) {
        self.connections.remove(&conn_id);
        if let Some(mut set) = self.user_connections.get_mut(&user_id) {
            set.remove(&conn_id);
            if set.is_empty() {
                drop(set);
                self.user_connections.remove(&user_id);
            }
        }
    }

    pub fn is_online(&self, user_id: Uuid) -> bool {
        self.user_connections
            .get(&user_id)
            .map(|s| !s.is_empty())
            .unwrap_or(false)
    }

    pub fn subscribe_to_chat(&self, chat_id: Uuid, user_id: Uuid) {
        self.chat_subscribers
            .entry(chat_id)
            .or_default()
            .insert(user_id);
    }

    pub fn unsubscribe_from_chat(&self, chat_id: Uuid, user_id: Uuid) {
        if let Some(mut set) = self.chat_subscribers.get_mut(&chat_id) {
            set.remove(&user_id);
        }
    }

    /// Send a message to all connections of a specific user
    pub fn send_to_user(&self, user_id: Uuid, msg: ServerMessage) {
        if let Some(conns) = self.user_connections.get(&user_id) {
            for conn_id in conns.iter() {
                if let Some(tx) = self.connections.get(conn_id) {
                    let _ = tx.send(msg.clone());
                }
            }
        }
    }

    /// Broadcast to all members currently subscribed to a chat
    pub fn broadcast_to_chat(&self, chat_id: Uuid, msg: ServerMessage, exclude_user: Option<Uuid>) {
        if let Some(users) = self.chat_subscribers.get(&chat_id) {
            for user_id in users.iter() {
                if exclude_user == Some(*user_id) {
                    continue;
                }
                self.send_to_user(*user_id, msg.clone());
            }
        }
    }

    pub fn online_users(&self) -> Vec<Uuid> {
        self.user_connections.iter().map(|e| *e.key()).collect()
    }
}
