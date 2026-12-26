use sqlx::PgPool;
use uuid::Uuid;

use super::models::*;
use crate::{
    auth::{password, JwtService},
    error::{AppError, AppResult},
};

pub async fn register(
    pool: &PgPool,
    jwt: &JwtService,
    req: RegisterRequest,
) -> AppResult<AuthResponse> {
    // Check uniqueness
    let exists: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM users WHERE username = $1 OR email = $2",
    )
    .bind(&req.username)
    .bind(&req.email)
    .fetch_optional(pool)
    .await?;

    if exists.is_some() {
        return Err(AppError::Conflict(
            "Username or email already taken".into(),
        ));
    }

    let password_hash = password::hash_password(&req.password)?;

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (username, email, password_hash, display_name)
        VALUES ($1, $2, $3, $4)
        RETURNING *
        "#,
    )
    .bind(&req.username)
    .bind(&req.email)
    .bind(&password_hash)
    .bind(&req.display_name)
    .fetch_one(pool)
    .await?;

    let access_token = jwt.create_access_token(user.id, &user.username)?;
    let refresh_token = jwt.create_refresh_token(user.id, &user.username)?;

    // Store refresh token hash (simple version – production should hash it)
    let _ = sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, NOW() + INTERVAL '7 days')",
    )
    .bind(user.id)
    .bind(&refresh_token)
    .execute(pool)
    .await;

    Ok(AuthResponse {
        access_token,
        refresh_token,
        user: user.into(),
    })
}

pub async fn login(
    pool: &PgPool,
    jwt: &JwtService,
    req: LoginRequest,
) -> AppResult<AuthResponse> {
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username = $1 OR email = $1",
    )
    .bind(&req.login)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::Unauthorized)?;

    if !password::verify_password(&req.password, &user.password_hash)? {
        return Err(AppError::Unauthorized);
    }

    let access_token = jwt.create_access_token(user.id, &user.username)?;
    let refresh_token = jwt.create_refresh_token(user.id, &user.username)?;

    let _ = sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, NOW() + INTERVAL '7 days')",
    )
    .bind(user.id)
    .bind(&refresh_token)
    .execute(pool)
    .await;

    Ok(AuthResponse {
        access_token,
        refresh_token,
        user: user.into(),
    })
}

pub async fn get_by_id(pool: &PgPool, id: Uuid) -> AppResult<PublicUser> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or(AppError::NotFound("User not found".into()))?;

    Ok(user.into())
}

pub async fn update_profile(
    pool: &PgPool,
    user_id: Uuid,
    req: UpdateProfileRequest,
) -> AppResult<PublicUser> {
    let user = sqlx::query_as::<_, User>(
        r#"
        UPDATE users
        SET display_name = COALESCE($2, display_name),
            avatar_url = COALESCE($3, avatar_url),
            updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(user_id)
    .bind(&req.display_name)
    .bind(&req.avatar_url)
    .fetch_one(pool)
    .await?;

    Ok(user.into())
}

/// Find users by username or display name (never by email).
pub async fn search(pool: &PgPool, requester_id: Uuid, query: &str) -> AppResult<Vec<PublicUser>> {
    let query = query.trim();
    if query.chars().count() < 2 {
        return Ok(Vec::new());
    }

    let users = sqlx::query_as::<_, User>(
        r#"
        SELECT * FROM users
        WHERE id <> $1
          AND (strpos(lower(username), lower($2)) > 0
               OR strpos(lower(COALESCE(display_name, '')), lower($2)) > 0)
        ORDER BY username
        LIMIT 10
        "#,
    )
    .bind(requester_id)
    .bind(query)
    .fetch_all(pool)
    .await?;

    Ok(users.into_iter().map(Into::into).collect())
}
