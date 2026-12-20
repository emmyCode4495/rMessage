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

pub async fn create_or_get_dm(
    pool: &PgPool,
    user_a: Uuid,
    user_b: Uuid,
) -> AppResult<Chat> {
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

pub async fn get_chat(pool: &PgPool, chat_id: Uuid, user_id: Uuid) -> AppResult<Chat> {
    // Ensure user is a member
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
