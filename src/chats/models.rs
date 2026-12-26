use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Chat {
    pub id: Uuid,
    pub r#type: String, // "dm" | "group"
    pub name: Option<String>,
    pub description: Option<String>,
    pub avatar_url: Option<String>,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ChatMember {
    pub chat_id: Uuid,
    pub user_id: Uuid,
    pub role: String,
    pub nickname: Option<String>,
    pub joined_at: DateTime<Utc>,
    pub last_read_at: Option<DateTime<Utc>>,
}

/// Public preview of a group the requester has not joined.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct DiscoverableGroup {
    pub id: Uuid,
    pub name: Option<String>,
    pub description: Option<String>,
    pub avatar_url: Option<String>,
    pub member_count: i64,
}

#[derive(Debug, Serialize)]
pub struct ChatWithMembers {
    #[serde(flatten)]
    pub chat: Chat,
    pub members: Vec<ChatMemberPublic>,
}

#[derive(Debug, Serialize, Clone)]
pub struct ChatMemberPublic {
    pub user_id: Uuid,
    pub role: String,
    pub nickname: Option<String>,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateGroupRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    pub description: Option<String>,
    pub member_ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct CreateDmRequest {
    pub user_id: Uuid,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateGroupRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    pub description: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddMembersRequest {
    pub user_ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct ChangeRoleRequest {
    /// "admin" | "member"  (owner cannot be assigned via this endpoint)
    pub role: String,
}

/// Role ranking for permission checks (higher = more power).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Member = 1,
    Admin = 2,
    Owner = 3,
}

impl Role {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "member" => Some(Role::Member),
            "admin" => Some(Role::Admin),
            "owner" => Some(Role::Owner),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Member => "member",
            Role::Admin => "admin",
            Role::Owner => "owner",
        }
    }

    /// Can this role manage (add/remove/kick) members of the target role?
    pub fn can_manage(&self, target: Role) -> bool {
        match self {
            Role::Owner => true,
            Role::Admin => target < Role::Admin,
            Role::Member => false,
        }
    }

    pub fn can_change_roles(&self) -> bool {
        matches!(self, Role::Owner | Role::Admin)
    }

    pub fn can_update_group(&self) -> bool {
        matches!(self, Role::Owner | Role::Admin)
    }

    pub fn can_delete_group(&self) -> bool {
        matches!(self, Role::Owner)
    }
}
