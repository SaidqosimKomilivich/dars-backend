/// JWT Token Generator & Validator
///
/// Access Token:  15 daqiqa, Bearer Authorization header
/// Refresh Token: 7 kun, HttpOnly Secure Cookie
///
/// JWT Payload (Claims):
/// - jti: Unique token ID (blacklist uchun)
/// - sub: User UUID
/// - username: Admin username
/// - role: "SUPER_ADMIN" | "ADMIN"
/// - iat: Issued at
/// - exp: Expires at

use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errors::AppError;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AccessClaims {
    pub jti: String,          // JWT unique ID (blacklist uchun)
    pub sub: String,          // User UUID (string format)
    pub username: String,
    pub role: String,
    pub iat: i64,             // Issued At
    pub exp: i64,             // Expires At
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RefreshClaims {
    pub jti: String,          // Refresh token unique ID
    pub sub: String,          // User UUID
    pub family: String,       // Token family (rotation detection)
    pub iat: i64,
    pub exp: i64,
}

pub struct JwtManager;

impl JwtManager {
    /// Access Token yaratish (15 daqiqa)
    pub fn create_access_token(
        user_id: Uuid,
        username: &str,
        role: &str,
        secret: &str,
    ) -> Result<(String, String), AppError> {
        let jti = Uuid::new_v4().to_string();
        let now = Utc::now();
        let exp = now + Duration::minutes(15);

        let claims = AccessClaims {
            jti: jti.clone(),
            sub: user_id.to_string(),
            username: username.to_string(),
            role: role.to_string(),
            iat: now.timestamp(),
            exp: exp.timestamp(),
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .map_err(|e| AppError::InternalError(format!("Access token yaratishda xato: {}", e)))?;

        Ok((token, jti))
    }

    /// Refresh Token yaratish (7 kun)
    pub fn create_refresh_token(
        user_id: Uuid,
        family: &str,
        secret: &str,
    ) -> Result<(String, String), AppError> {
        let jti = Uuid::new_v4().to_string();
        let now = Utc::now();
        let exp = now + Duration::days(7);

        let claims = RefreshClaims {
            jti: jti.clone(),
            sub: user_id.to_string(),
            family: family.to_string(),
            iat: now.timestamp(),
            exp: exp.timestamp(),
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .map_err(|e| AppError::InternalError(format!("Refresh token yaratishda xato: {}", e)))?;

        Ok((token, jti))
    }

    /// Access Token tekshirish
    pub fn verify_access_token(token: &str, secret: &str) -> Result<AccessClaims, AppError> {
        let token_data = decode::<AccessClaims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|e| match e.kind() {
            jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                AppError::Unauthorized("Token muddati tugagan".to_string())
            }
            _ => AppError::Unauthorized(format!("Token yaroqsiz: {}", e)),
        })?;

        Ok(token_data.claims)
    }

    /// Refresh Token tekshirish
    pub fn verify_refresh_token(token: &str, secret: &str) -> Result<RefreshClaims, AppError> {
        let mut validation = Validation::default();
        validation.validate_exp = true;

        let token_data = decode::<RefreshClaims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &validation,
        )
        .map_err(|e| match e.kind() {
            jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                AppError::Unauthorized("Refresh token muddati tugagan. Qayta login qiling.".to_string())
            }
            _ => AppError::Unauthorized(format!("Refresh token yaroqsiz: {}", e)),
        })?;

        Ok(token_data.claims)
    }
}
