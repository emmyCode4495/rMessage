use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: Uuid,          // user id
    pub username: String,
    pub exp: i64,
    pub iat: i64,
    pub token_type: String, // "access" | "refresh"
}

pub struct JwtService {
    secret: String,
    access_expiry_secs: i64,
    refresh_expiry_secs: i64,
}

impl JwtService {
    pub fn new(secret: String, access_expiry_secs: i64, refresh_expiry_secs: i64) -> Self {
        Self {
            secret,
            access_expiry_secs,
            refresh_expiry_secs,
        }
    }

    pub fn create_access_token(&self, user_id: Uuid, username: &str) -> AppResult<String> {
        self.create_token(user_id, username, "access", self.access_expiry_secs)
    }

    pub fn create_refresh_token(&self, user_id: Uuid, username: &str) -> AppResult<String> {
        self.create_token(user_id, username, "refresh", self.refresh_expiry_secs)
    }

    fn create_token(
        &self,
        user_id: Uuid,
        username: &str,
        token_type: &str,
        expiry_secs: i64,
    ) -> AppResult<String> {
        let now = Utc::now();
        let claims = Claims {
            sub: user_id,
            username: username.to_string(),
            iat: now.timestamp(),
            exp: (now + Duration::seconds(expiry_secs)).timestamp(),
            token_type: token_type.to_string(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .map_err(|e| AppError::Internal(anyhow::anyhow!("JWT encode error: {}", e)))
    }

    pub fn verify_access_token(&self, token: &str) -> AppResult<Claims> {
        let claims = self.decode(token)?;
        if claims.token_type != "access" {
            return Err(AppError::Unauthorized);
        }
        Ok(claims)
    }

    pub fn verify_refresh_token(&self, token: &str) -> AppResult<Claims> {
        let claims = self.decode(token)?;
        if claims.token_type != "refresh" {
            return Err(AppError::Unauthorized);
        }
        Ok(claims)
    }

    fn decode(&self, token: &str) -> AppResult<Claims> {
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes()),
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|_| AppError::Unauthorized)
    }
}
