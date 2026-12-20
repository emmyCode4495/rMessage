//! Push notifications module (placeholder).
//!
//! Future work:
//! - FCM / APNs integration
//! - Worker that listens to Redis pub/sub for offline users
//! - Device token storage

pub struct NotificationService;

impl NotificationService {
    pub async fn send_push(_user_id: uuid::Uuid, _title: &str, _body: &str) {
        // TODO
    }
}
