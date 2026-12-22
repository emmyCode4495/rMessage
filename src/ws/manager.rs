use std::collections::HashSet;
use std::sync::Arc;

use dashmap::DashMap;
use tokio::sync::{broadcast, mpsc};
use uuid::Uuid;

use super::protocol::ServerMessage;
use crate::redis as redis_mod;

/// Manages all active WebSocket connections on this instance.
/// One user can have multiple connections (multiple tabs/devices).
/// Cross-instance fan-out is done via Redis Pub/Sub.
#[derive(Clone)]
pub struct ConnectionManager {
    /// user_id -> set of connection ids
    user_connections: Arc<DashMap<Uuid, HashSet<Uuid>>>,
    /// connection_id -> sender
    connections: Arc<DashMap<Uuid, broadcast::Sender<ServerMessage>>>,
    /// chat_id -> set of user_ids currently "joined" (subscribed) on this instance
    chat_subscribers: Arc<DashMap<Uuid, HashSet<Uuid>>>,
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            user_connections: Arc::new(DashMap::new()),
            connections: Arc::new(DashMap::new()),
            chat_subscribers: Arc::new(DashMap::new()),
        }
    }

    pub fn register(&self, user_id: Uuid, conn_id: Uuid) -> broadcast::Receiver<ServerMessage> {
        let (tx, rx) = broadcast::channel(128);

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

    /// True if this instance still has at least one live connection for the user.
    pub fn is_online_locally(&self, user_id: Uuid) -> bool {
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
            if set.is_empty() {
                drop(set);
                self.chat_subscribers.remove(&chat_id);
            }
        }
    }

    /// Send a message to all local connections of a specific user.
    pub fn send_to_user_local(&self, user_id: Uuid, msg: ServerMessage) {
        if let Some(conns) = self.user_connections.get(&user_id) {
            for conn_id in conns.iter() {
                if let Some(tx) = self.connections.get(conn_id) {
                    let _ = tx.send(msg.clone());
                }
            }
        }
    }

    /// Broadcast to all members currently subscribed to a chat on this instance.
    pub fn broadcast_to_chat_local(
        &self,
        chat_id: Uuid,
        msg: ServerMessage,
        exclude_user: Option<Uuid>,
    ) {
        if let Some(users) = self.chat_subscribers.get(&chat_id) {
            for user_id in users.iter() {
                if exclude_user == Some(*user_id) {
                    continue;
                }
                self.send_to_user_local(*user_id, msg.clone());
            }
        }
    }

    pub fn online_users_local(&self) -> Vec<Uuid> {
        self.user_connections.iter().map(|e| *e.key()).collect()
    }

    /// Handle an event that arrived via Redis Pub/Sub.
    /// Routes by channel name so we only deliver to the relevant local sockets.
    pub fn handle_remote_event(&self, channel: &str, msg: ServerMessage) {
        if channel == redis_mod::keys::presence_channel() {
            // Presence updates go to every local connection
            for entry in self.user_connections.iter() {
                self.send_to_user_local(*entry.key(), msg.clone());
            }
            return;
        }

        if let Some(chat_id_str) = channel.strip_prefix("chat:") {
            if let Ok(chat_id) = Uuid::parse_str(chat_id_str) {
                self.broadcast_to_chat_local(chat_id, msg, None);
            }
            return;
        }

        if let Some(user_id_str) = channel.strip_prefix("user:") {
            if let Ok(user_id) = Uuid::parse_str(user_id_str) {
                self.send_to_user_local(user_id, msg);
            }
        }
    }

    /// Spawn the background task that drains Redis Pub/Sub into local connections.
    pub fn start_redis_bridge(self: &Arc<Self>, redis_url: String) {
        let (tx, mut rx) = mpsc::unbounded_channel::<(String, ServerMessage)>();
        let manager = Arc::clone(self);

        tokio::spawn(async move {
            while let Some((channel, msg)) = rx.recv().await {
                manager.handle_remote_event(&channel, msg);
            }
        });

        // Spawn the Redis subscriber that feeds this channel
        tokio::spawn(async move {
            redis_mod::start_pubsub_listener(redis_url, tx).await;
        });
    }
}
