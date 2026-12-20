use sqlx::PgPool;
use uuid::Uuid;

use super::models::*;
use crate::{
    chats::service as chat_service,
    error::{AppError, AppResult},
};

pub async fn send_message(
    pool: &PgPool,
    chat_id: Uuid,
    sender_id: Uuid,
    req: SendMessageRequest,
) -> AppResult<Message> {
    if !chat_service::is_member(pool, chat_id, sender_id).await? {
        return Err(AppError::Forbidden("Not a member of this chat".into()));
    }

    if req.content.as_ref().map(|c| c.trim().is_empty()).unwrap_or(true) {
        // Allow empty content only if there will be attachments (handled later)
        // For pure text messages we require content
    }

    let message = sqlx::query_as::<_, Message>(
        r#"
        INSERT INTO messages (chat_id, sender_id, content, reply_to_id)
        VALUES ($1, $2, $3, $4)
        RETURNING *
        "#,
    )
    .bind(chat_id)
    .bind(sender_id)
    .bind(&req.content)
    .bind(req.reply_to_id)
    .fetch_one(pool)
    .await?;

    // Touch chat updated_at
    let _ = sqlx::query("UPDATE chats SET updated_at = NOW() WHERE id = $1")
        .bind(chat_id)
        .execute(pool)
        .await;

    Ok(message)
}

pub async fn get_messages(
    pool: &PgPool,
    chat_id: Uuid,
    user_id: Uuid,
    before: Option<Uuid>,
    limit: i64,
) -> AppResult<PaginatedMessages> {
    if !chat_service::is_member(pool, chat_id, user_id).await? {
        return Err(AppError::Forbidden("Not a member of this chat".into()));
    }

    let limit = limit.clamp(1, 100);

    let messages: Vec<Message> = if let Some(before_id) = before {
        // Cursor-based: get messages older than the cursor
        sqlx::query_as(
            r#"
            SELECT m.* FROM messages m
            WHERE m.chat_id = $1
              AND m.deleted_at IS NULL
              AND (m.created_at, m.id) < (
                  SELECT created_at, id FROM messages WHERE id = $2
              )
            ORDER BY m.created_at DESC, m.id DESC
            LIMIT $3
            "#,
        )
        .bind(chat_id)
        .bind(before_id)
        .bind(limit + 1)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            r#"
            SELECT m.* FROM messages m
            WHERE m.chat_id = $1 AND m.deleted_at IS NULL
            ORDER BY m.created_at DESC, m.id DESC
            LIMIT $2
            "#,
        )
        .bind(chat_id)
        .bind(limit + 1)
        .fetch_all(pool)
        .await?
    };

    let has_more = messages.len() as i64 > limit;
    let mut messages = messages;
    if has_more {
        messages.pop();
    }

    let next_cursor = messages.last().map(|m| m.id);

    // Enrich with sender info (simple version – can be optimized with JOIN)
    let mut enriched = Vec::with_capacity(messages.len());
    for msg in messages {
        let sender: Option<(String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT username, display_name, avatar_url FROM users WHERE id = $1",
        )
        .bind(msg.sender_id)
        .fetch_optional(pool)
        .await?;

        let attachments = sqlx::query_as::<_, Attachment>(
            "SELECT * FROM attachments WHERE message_id = $1",
        )
        .bind(msg.id)
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        let (username, display_name, avatar) = sender.unwrap_or_default();

        enriched.push(MessageWithSender {
            message: msg,
            sender_username: Some(username),
            sender_display_name: display_name,
            sender_avatar_url: avatar,
            attachments,
        });
    }

    // Return in chronological order (oldest first) for UI convenience
    enriched.reverse();

    Ok(PaginatedMessages {
        messages: enriched,
        has_more,
        next_cursor,
    })
}

pub async fn mark_read(
    pool: &PgPool,
    chat_id: Uuid,
    user_id: Uuid,
    message_id: Uuid,
) -> AppResult<()> {
    if !chat_service::is_member(pool, chat_id, user_id).await? {
        return Err(AppError::Forbidden("Not a member of this chat".into()));
    }

    // Update last_read_at on membership
    sqlx::query(
        "UPDATE chat_members SET last_read_at = NOW() WHERE chat_id = $1 AND user_id = $2",
    )
    .bind(chat_id)
    .bind(user_id)
    .execute(pool)
    .await?;

    // Upsert receipt
    sqlx::query(
        r#"
        INSERT INTO message_receipts (message_id, user_id, read_at)
        VALUES ($1, $2, NOW())
        ON CONFLICT (message_id, user_id)
        DO UPDATE SET read_at = NOW()
        "#,
    )
    .bind(message_id)
    .bind(user_id)
    .execute(pool)
    .await?;

    Ok(())
}
