/// Auth Session Manager
///
/// Refresh tokenlarni PostgreSQL da saqlaydi.
/// Token Rotation: Har yangilanishda eski revoke, yangi yaratiladi.
/// Token Family: Bir family ichida o'g'irlangan token ishlatilsa — barcha session bekor qilinadi.

use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;

pub struct SessionManager;

impl SessionManager {
    /// Yangi refresh tokenni DB ga saqlash
    pub async fn save_refresh_token(
        pool: &PgPool,
        user_id: Uuid,
        token_hash: &str,
        _family: &str,
    ) -> Result<(), AppError> {
        let expires_at: DateTime<Utc> = Utc::now() + Duration::days(7);
        sqlx::query(
            "INSERT INTO refresh_tokens (user_id, token_hash, expires_at, is_revoked)
             VALUES ($1, $2, $3, FALSE)",
        )
        .bind(user_id)
        .bind(token_hash)
        .bind(expires_at)
        .execute(pool)
        .await?;
        Ok(())
    }

    /// Refresh tokenni tekshirish va bekor qilish (Token Rotation)
    pub async fn rotate_refresh_token(
        pool: &PgPool,
        old_token_hash: &str,
    ) -> Result<Uuid, AppError> {
        // Eski tokenni topamiz
        let row = sqlx::query_as::<_, (Uuid, bool, DateTime<Utc>)>(
            "SELECT user_id, is_revoked, expires_at FROM refresh_tokens WHERE token_hash = $1",
        )
        .bind(old_token_hash)
        .fetch_optional(pool)
        .await?;

        match row {
            None => Err(AppError::Unauthorized("Refresh token topilmadi".to_string())),
            Some((user_id, is_revoked, expires_at)) => {
                if is_revoked {
                    // Token Theft Detection: Bekor qilingan token qayta ishlatildi!
                    // Barcha sessionlarni o'chiramiz (nuclear option)
                    tracing::warn!(
                        "🚨 TOKEN REUSE DETECTED for user_id={}. Revoking all sessions!",
                        user_id
                    );
                    Self::revoke_all_user_sessions(pool, user_id).await?;
                    return Err(AppError::Unauthorized(
                        "Xavfsizlik buzilishi aniqlandi. Barcha sessionlar bekor qilindi. Qayta login qiling.".to_string(),
                    ));
                }
                if expires_at < Utc::now() {
                    return Err(AppError::Unauthorized(
                        "Refresh token muddati tugagan".to_string(),
                    ));
                }
                // Eski tokenni revoke qilamiz
                sqlx::query("UPDATE refresh_tokens SET is_revoked = TRUE WHERE token_hash = $1")
                    .bind(old_token_hash)
                    .execute(pool)
                    .await?;
                Ok(user_id)
            }
        }
    }

    /// Foydalanuvchining barcha sessionlarini bekor qilish (logout all / security breach)
    pub async fn revoke_all_user_sessions(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
        sqlx::query("UPDATE refresh_tokens SET is_revoked = TRUE WHERE user_id = $1 AND is_revoked = FALSE")
            .bind(user_id)
            .execute(pool)
            .await?;
        Ok(())
    }

    /// Muddati tugagan refresh tokenlarni tozalash (background task uchun)
    pub async fn cleanup_expired_tokens(pool: &PgPool) -> Result<u64, AppError> {
        let result = sqlx::query("DELETE FROM refresh_tokens WHERE expires_at < NOW()")
            .execute(pool)
            .await?;
        Ok(result.rows_affected())
    }
}
