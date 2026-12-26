use sqlx::PgPool;
use uuid::Uuid;

use super::models::*;
use crate::error::{AppError, AppResult};

pub async fn create_group(
    pool: &PgPool,
    creator_id: Uuid,
    req: CreateGroupRequest,
) -> AppResult<Chat> {
    let mut tx = pool.begin().await?;

    let chat = sqlx::query_as::<_, Chat>(
        r#"
        INSERT INTO chats (type, name, description, created_by)
        VALUES ('group', $1, $2, $3)
        RETURNING *
        "#,
    )
    .bind(&req.name)
    .bind(&req.description)
    .bind(creator_id)
    .fetch_one(&mut *tx)
    .await?;

    // Add creator as owner
    sqlx::query(
        "INSERT INTO chat_members (chat_id, user_id, role) VALUES ($1, $2, 'owner')",
    )
    .bind(chat.id)
    .bind(creator_id)
    .execute(&mut *tx)
    .await?;

    // Add other members
    for member_id in &req.member_ids {
        if *member_id != creator_id {
            sqlx::query(
                "INSERT INTO chat_members (chat_id, user_id, role) VALUES ($1, $2, 'member') ON CONFLICT DO NOTHING",
            )
            .bind(chat.id)
            .bind(member_id)
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await?;
    Ok(chat)
}

pub async fn create_or_get_dm(pool: &PgPool, user_a: Uuid, user_b: Uuid) -> AppResult<Chat> {
    // Look for existing DM between the two users
    let existing: Option<Chat> = sqlx::query_as(
        r#"
        SELECT c.* FROM chats c
        JOIN chat_members m1 ON m1.chat_id = c.id AND m1.user_id = $1
        JOIN chat_members m2 ON m2.chat_id = c.id AND m2.user_id = $2
        WHERE c.type = 'dm'
        LIMIT 1
        "#,
    )
    .bind(user_a)
    .bind(user_b)
    .fetch_optional(pool)
    .await?;

    if let Some(chat) = existing {
        return Ok(chat);
    }

    let mut tx = pool.begin().await?;

    let chat = sqlx::query_as::<_, Chat>(
        "INSERT INTO chats (type, created_by) VALUES ('dm', $1) RETURNING *",
    )
    .bind(user_a)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO chat_members (chat_id, user_id, role) VALUES ($1, $2, 'member'), ($1, $3, 'member')",
    )
    .bind(chat.id)
    .bind(user_a)
    .bind(user_b)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(chat)
}

pub async fn list_user_chats(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<Chat>> {
    let chats = sqlx::query_as::<_, Chat>(
        r#"
        SELECT c.* FROM chats c
        JOIN chat_members m ON m.chat_id = c.id
        WHERE m.user_id = $1
        ORDER BY c.updated_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(chats)
}

pub async fn discover_groups(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<DiscoverableGroup>> {
    let groups = sqlx::query_as::<_, DiscoverableGroup>(
        r#"
        SELECT c.id, c.name, c.description, c.avatar_url, COUNT(m.user_id) AS member_count
        FROM chats c
        LEFT JOIN chat_members m ON m.chat_id = c.id
        WHERE c.type = 'group'
          AND NOT EXISTS (SELECT 1 FROM chat_members x WHERE x.chat_id = c.id AND x.user_id = $1)
        GROUP BY c.id
        ORDER BY c.created_at DESC
        LIMIT 100
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(groups)
}

/// Join a group yourself. Returns false if already a member. DMs can never be joined.
pub async fn join_group(pool: &PgPool, chat_id: Uuid, user_id: Uuid) -> AppResult<bool> {
    let group: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM chats WHERE id = $1 AND type = 'group'")
            .bind(chat_id)
            .fetch_optional(pool)
            .await?;
    if group.is_none() {
        return Err(AppError::NotFound("Group not found".into()));
    }

    let res = sqlx::query(
        "INSERT INTO chat_members (chat_id, user_id, role) VALUES ($1, $2, 'member') ON CONFLICT DO NOTHING",
    )
    .bind(chat_id)
    .bind(user_id)
    .execute(pool)
    .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn get_chat(pool: &PgPool, chat_id: Uuid, user_id: Uuid) -> AppResult<Chat> {
    let chat = sqlx::query_as::<_, Chat>(
        r#"
        SELECT c.* FROM chats c
        JOIN chat_members m ON m.chat_id = c.id
        WHERE c.id = $1 AND m.user_id = $2
        "#,
    )
    .bind(chat_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::NotFound("Chat not found or access denied".into()))?;

    Ok(chat)
}

pub async fn is_member(pool: &PgPool, chat_id: Uuid, user_id: Uuid) -> AppResult<bool> {
    let row: Option<(Uuid,)> = sqlx::query_as(
        "SELECT user_id FROM chat_members WHERE chat_id = $1 AND user_id = $2",
    )
    .bind(chat_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.is_some())
}

pub async fn get_member_role(
    pool: &PgPool,
    chat_id: Uuid,
    user_id: Uuid,
) -> AppResult<Option<Role>> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT role FROM chat_members WHERE chat_id = $1 AND user_id = $2",
    )
    .bind(chat_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.and_then(|(r,)| Role::from_str(&r)))
}

pub async fn require_member(pool: &PgPool, chat_id: Uuid, user_id: Uuid) -> AppResult<Role> {
    get_member_role(pool, chat_id, user_id)
        .await?
        .ok_or(AppError::Forbidden("Not a member of this chat".into()))
}

pub async fn list_members(
    pool: &PgPool,
    chat_id: Uuid,
    requester_id: Uuid,
) -> AppResult<Vec<ChatMemberPublic>> {
    // Must be a member to list
    require_member(pool, chat_id, requester_id).await?;

    let rows = sqlx::query_as::<_, (Uuid, String, Option<String>, Option<String>, Option<String>, Option<String>)>(
        r#"
        SELECT m.user_id, m.role, m.nickname, u.username, u.display_name, u.avatar_url
        FROM chat_members m
        JOIN users u ON u.id = m.user_id
        WHERE m.chat_id = $1
        ORDER BY
            CASE m.role WHEN 'owner' THEN 0 WHEN 'admin' THEN 1 ELSE 2 END,
            m.joined_at ASC
        "#,
    )
    .bind(chat_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(user_id, role, nickname, username, display_name, avatar_url)| {
            ChatMemberPublic {
                user_id,
                role,
                nickname,
                username,
                display_name,
                avatar_url,
            }
        })
        .collect())
}

pub async fn get_chat_with_members(
    pool: &PgPool,
    chat_id: Uuid,
    user_id: Uuid,
) -> AppResult<ChatWithMembers> {
    let chat = get_chat(pool, chat_id, user_id).await?;
    let members = list_members(pool, chat_id, user_id).await?;
    Ok(ChatWithMembers { chat, members })
}

pub async fn update_group(
    pool: &PgPool,
    chat_id: Uuid,
    actor_id: Uuid,
    req: UpdateGroupRequest,
) -> AppResult<Chat> {
    let role = require_member(pool, chat_id, actor_id).await?;
    if !role.can_update_group() {
        return Err(AppError::Forbidden(
            "Only owners and admins can update the group".into(),
        ));
    }

    // Ensure it's a group
    let chat = get_chat(pool, chat_id, actor_id).await?;
    if chat.r#type != "group" {
        return Err(AppError::BadRequest("Cannot update a DM this way".into()));
    }

    let chat = sqlx::query_as::<_, Chat>(
        r#"
        UPDATE chats SET
            name = COALESCE($1, name),
            description = COALESCE($2, description),
            avatar_url = COALESCE($3, avatar_url),
            updated_at = NOW()
        WHERE id = $4
        RETURNING *
        "#,
    )
    .bind(&req.name)
    .bind(&req.description)
    .bind(&req.avatar_url)
    .bind(chat_id)
    .fetch_one(pool)
    .await?;

    Ok(chat)
}

pub async fn add_members(
    pool: &PgPool,
    chat_id: Uuid,
    actor_id: Uuid,
    user_ids: &[Uuid],
) -> AppResult<Vec<Uuid>> {
    let role = require_member(pool, chat_id, actor_id).await?;
    if !role.can_manage(Role::Member) {
        return Err(AppError::Forbidden(
            "Only owners and admins can add members".into(),
        ));
    }

    let chat = get_chat(pool, chat_id, actor_id).await?;
    if chat.r#type != "group" {
        return Err(AppError::BadRequest("Cannot add members to a DM".into()));
    }

    let mut added = Vec::new();
    for uid in user_ids {
        if *uid == actor_id {
            continue;
        }
        let res = sqlx::query(
            "INSERT INTO chat_members (chat_id, user_id, role) VALUES ($1, $2, 'member') ON CONFLICT DO NOTHING",
        )
        .bind(chat_id)
        .bind(uid)
        .execute(pool)
        .await?;
        if res.rows_affected() > 0 {
            added.push(*uid);
        }
    }

    Ok(added)
}

pub async fn remove_member(
    pool: &PgPool,
    chat_id: Uuid,
    actor_id: Uuid,
    target_id: Uuid,
) -> AppResult<()> {
    let actor_role = require_member(pool, chat_id, actor_id).await?;
    let target_role = require_member(pool, chat_id, target_id).await?;

    // Leaving yourself is always allowed (except sole owner – transfer first)
    if actor_id == target_id {
        if target_role == Role::Owner {
            // Check if there are other owners
            let owners: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM chat_members WHERE chat_id = $1 AND role = 'owner'",
            )
            .bind(chat_id)
            .fetch_one(pool)
            .await?;
            if owners <= 1 {
                return Err(AppError::BadRequest(
                    "Transfer ownership before leaving as the sole owner".into(),
                ));
            }
        }
    } else {
        // Kicking someone else
        if !actor_role.can_manage(target_role) {
            return Err(AppError::Forbidden(
                "Insufficient permissions to remove this member".into(),
            ));
        }
        if target_role == Role::Owner {
            return Err(AppError::Forbidden("Cannot remove the owner".into()));
        }
    }

    sqlx::query("DELETE FROM chat_members WHERE chat_id = $1 AND user_id = $2")
        .bind(chat_id)
        .bind(target_id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn change_role(
    pool: &PgPool,
    chat_id: Uuid,
    actor_id: Uuid,
    target_id: Uuid,
    new_role_str: &str,
) -> AppResult<()> {
    let new_role = Role::from_str(new_role_str)
        .filter(|r| *r != Role::Owner)
        .ok_or(AppError::BadRequest(
            "Role must be 'admin' or 'member'".into(),
        ))?;

    let actor_role = require_member(pool, chat_id, actor_id).await?;
    let target_role = require_member(pool, chat_id, target_id).await?;

    if !actor_role.can_change_roles() {
        return Err(AppError::Forbidden(
            "Only owners and admins can change roles".into(),
        ));
    }

    // Admins can only demote/promote members, not other admins or owners
    if actor_role == Role::Admin && target_role >= Role::Admin {
        return Err(AppError::Forbidden(
            "Admins cannot change roles of other admins or owners".into(),
        ));
    }

    if target_role == Role::Owner {
        return Err(AppError::Forbidden(
            "Cannot change the owner's role; transfer ownership instead".into(),
        ));
    }

    if actor_id == target_id {
        return Err(AppError::BadRequest("Cannot change your own role".into()));
    }

    sqlx::query("UPDATE chat_members SET role = $1 WHERE chat_id = $2 AND user_id = $3")
        .bind(new_role.as_str())
        .bind(chat_id)
        .bind(target_id)
        .execute(pool)
        .await?;

    Ok(())
}

/// Transfer ownership to another member. Caller must be the current owner.
pub async fn transfer_ownership(
    pool: &PgPool,
    chat_id: Uuid,
    actor_id: Uuid,
    new_owner_id: Uuid,
) -> AppResult<()> {
    let actor_role = require_member(pool, chat_id, actor_id).await?;
    if actor_role != Role::Owner {
        return Err(AppError::Forbidden("Only the owner can transfer ownership".into()));
    }

    let _ = require_member(pool, chat_id, new_owner_id).await?;

    if actor_id == new_owner_id {
        return Err(AppError::BadRequest("Already the owner".into()));
    }

    let mut tx = pool.begin().await?;

    sqlx::query("UPDATE chat_members SET role = 'owner' WHERE chat_id = $1 AND user_id = $2")
        .bind(chat_id)
        .bind(new_owner_id)
        .execute(&mut *tx)
        .await?;

    sqlx::query("UPDATE chat_members SET role = 'admin' WHERE chat_id = $1 AND user_id = $2")
        .bind(chat_id)
        .bind(actor_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(())
}
