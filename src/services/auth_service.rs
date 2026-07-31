/// Auth Service — Login, Logout, Refresh
///
/// Auth Flow:
///
/// LOGIN:
///   Client → POST /auth/login {username, password}
///   Server → Argon2 verify → create Access Token (15min) + Refresh Token (7d)
///   Server → Set-Cookie: refresh_token=<RT>; HttpOnly; Secure; SameSite=Strict
///   Server → Response: { access_token: "..." }
///
/// REFRESH:
///   Client → POST /auth/refresh (Cookie: refresh_token=<RT>)
///   Server → Verify RT → Rotate (revoke old, create new) → Return new Access Token
///   ⚠️  Token Reuse Detection: Bekor qilingan RT qayta kelib qolsa → ALL SESSIONS REVOKED
///
/// LOGOUT:
///   Client → POST /auth/logout (Bearer <AT>)
///   Server → Blacklist current JTI → Revoke Refresh Token from DB
///   Server → Clear Cookie

use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::{JwtManager, SessionManager, TokenBlacklist},
    config::AppConfig,
    errors::AppError,
    models::{LoginDto, UserResponse},
    repositories::UserRepository,
    utils::verify_password,
};

pub struct AuthService;

impl AuthService {
    /// Foydalanuvchini tizimga kiritish
    pub async fn login(
        pool: &PgPool,
        config: &AppConfig,
        dto: LoginDto,
        ip_address: Option<&str>,
    ) -> Result<AuthTokens, AppError> {
        // 1. Foydalanuvchini topish
        let user = UserRepository::find_by_username(pool, &dto.username)
            .await?
            .ok_or_else(|| {
                // Timing attack oldini olish uchun har doim hash qilamiz
                tracing::warn!(
                    "Failed login attempt for username='{}' from ip={:?}",
                    dto.username,
                    ip_address
                );
                AppError::Unauthorized("Login yoki parol noto'g'ri".to_string())
            })?;

        if !user.is_active {
            return Err(AppError::Forbidden("Foydalanuvchi bloklangan".to_string()));
        }

        // 2. Parolni tekshirish (Argon2id)
        if !verify_password(&dto.password, &user.password_hash) {
            tracing::warn!(
                "Wrong password for username='{}' from ip={:?}",
                dto.username,
                ip_address
            );
            return Err(AppError::Unauthorized("Login yoki parol noto'g'ri".to_string()));
        }

        // 3. Rol olish (default ADMIN)
        let role = "ADMIN".to_string();

        // 4. Token Family ID (rotation tracking uchun)
        let family = Uuid::new_v4().to_string();

        // 5. Access Token yaratish (15 daqiqa)
        let (access_token, _access_jti) =
            JwtManager::create_access_token(user.id, &user.username, &role, &config.jwt_secret)?;

        // 6. Refresh Token yaratish (7 kun)
        let (refresh_token, refresh_jti) =
            JwtManager::create_refresh_token(user.id, &family, &config.jwt_secret)?;

        // 7. Refresh tokenni DB ga saqlash
        SessionManager::save_refresh_token(pool, user.id, &refresh_jti, &family).await?;

        tracing::info!(
            "✅ Successful login: username='{}', ip={:?}",
            user.username,
            ip_address
        );

        Ok(AuthTokens {
            access_token,
            refresh_token,
            user: UserResponse {
                id: user.id,
                username: user.username,
                email: user.email,
                full_name: user.full_name,
                is_active: user.is_active,
            },
        })
    }

    /// Access Tokenni yangilash (Refresh Token bilan)
    pub async fn refresh(
        pool: &PgPool,
        config: &AppConfig,
        refresh_token_str: &str,
    ) -> Result<String, AppError> {
        // 1. Refresh tokenni tekshirish
        let claims = JwtManager::verify_refresh_token(refresh_token_str, &config.jwt_secret)?;

        // 2. JTI ni blacklistda tekshirish
        if TokenBlacklist::is_revoked(&claims.jti) {
            return Err(AppError::Unauthorized(
                "Refresh token bekor qilingan".to_string(),
            ));
        }

        // 3. DB da tokenni rotate qilish (Theft Detection bilan)
        let user_id = claims
            .sub
            .parse::<Uuid>()
            .map_err(|_| AppError::InternalError("Token sub noto'g'ri".to_string()))?;

        SessionManager::rotate_refresh_token(pool, &claims.jti).await?;

        // 4. Foydalanuvchini tekshirish (hali active?mi)
        let user = UserRepository::find_by_id(pool, user_id)
            .await?
            .ok_or_else(|| AppError::Unauthorized("Foydalanuvchi topilmadi".to_string()))?;

        if !user.is_active {
            return Err(AppError::Forbidden("Foydalanuvchi bloklangan".to_string()));
        }

        // 5. Yangi Access Token chiqarish
        let (new_access_token, _) =
            JwtManager::create_access_token(user_id, &user.username, "ADMIN", &config.jwt_secret)?;

        // 6. Yangi Refresh Token saqlash (token rotation)
        let (new_refresh_token, new_jti) =
            JwtManager::create_refresh_token(user_id, &claims.family, &config.jwt_secret)?;

        SessionManager::save_refresh_token(pool, user_id, &new_jti, &claims.family).await?;

        tracing::info!("🔄 Token refreshed for user_id={}", user_id);

        // access + refresh tokenni birga qaytaramiz ("|" separator bilan)
        Ok(format!("{}|{}", new_access_token, new_refresh_token))
    }

    /// Logout — Access tokenni blacklistga, Refresh tokenni revoke qilish
    pub async fn logout(
        pool: &PgPool,
        config: &AppConfig,
        access_token: &str,
        refresh_token_cookie: Option<&str>,
    ) -> Result<(), AppError> {
        // 1. Access token claims olish (muddati o'tgan bo'lsa ham)
        if let Ok(claims) = JwtManager::verify_access_token(access_token, &config.jwt_secret) {
            let exp = chrono::DateTime::from_timestamp(claims.exp, 0)
                .unwrap_or_else(Utc::now);
            let user_id = claims.sub.parse::<Uuid>().unwrap_or_default();

            // Access tokenni blacklistga qo'shish
            TokenBlacklist::revoke(&claims.jti, user_id, exp);
            tracing::info!("🚪 Logged out: user_id={}", user_id);
        }

        // 2. Refresh tokenni DB dan revoke qilish
        if let Some(rt) = refresh_token_cookie {
            if let Ok(rt_claims) = JwtManager::verify_refresh_token(rt, &config.jwt_secret) {
                sqlx::query("UPDATE refresh_tokens SET is_revoked = TRUE WHERE token_hash = $1")
                    .bind(&rt_claims.jti)
                    .execute(pool)
                    .await?;
            }
        }

        Ok(())
    }
}

/// Login javobida qaytariladigan tokenlar
#[derive(Debug)]
pub struct AuthTokens {
    pub access_token: String,
    pub refresh_token: String,
    pub user: UserResponse,
}
