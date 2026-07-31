/// JWT Extractor — Actix-Web FromRequest
///
/// Har bir so'rovda:
/// 1. Authorization: Bearer <token> headerini oladi
/// 2. Token imzosini tekshiradi
/// 3. Muddatini tekshiradi (jsonwebtoken bilan)
/// 4. JTI ni blacklistda tekshiradi (revoke bo'lganmi?)
/// 5. Roleni tekshiradi

use actix_web::{dev::Payload, web, FromRequest, HttpRequest};
use futures_util::future::{ready, Ready};
use uuid::Uuid;

use crate::{
    auth::{AccessClaims, JwtManager, TokenBlacklist},
    config::AppConfig,
    errors::AppError,
};

/// Verifikatsiyadan o'tgan admin ma'lumotlari
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct AuthenticatedAdmin {
    pub user_id: Uuid,
    pub username: String,
    pub role: String,
    pub jti: String,
}

impl FromRequest for AuthenticatedAdmin {
    type Error = AppError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        ready(extract_admin(req))
    }
}

fn extract_admin(req: &HttpRequest) -> Result<AuthenticatedAdmin, AppError> {
    // 1. Authorization headerini olish
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Authorization header yo'q".to_string()))?;

    if !auth_header.starts_with("Bearer ") {
        return Err(AppError::Unauthorized(
            "Authorization header 'Bearer <token>' formatida bo'lishi kerak".to_string(),
        ));
    }

    let token = &auth_header[7..];

    // 2. Config dan secret olish
    let config = req
        .app_data::<web::Data<AppConfig>>()
        .ok_or_else(|| AppError::InternalError("App konfiguratsiyasi topilmadi".to_string()))?;

    // 3. Token imzosi va muddatini tekshirish
    let claims: AccessClaims = JwtManager::verify_access_token(token, &config.jwt_secret)?;

    // 4. JTI ni blacklistda tekshirish
    if TokenBlacklist::is_revoked(&claims.jti) {
        return Err(AppError::Unauthorized(
            "Token bekor qilingan. Qayta login qiling.".to_string(),
        ));
    }

    // 5. Rol tekshirish
    if claims.role != "ADMIN" && claims.role != "SUPER_ADMIN" {
        return Err(AppError::Forbidden(
            "Ruxsat yo'q: Faqat administratorlar".to_string(),
        ));
    }

    let user_id = claims
        .sub
        .parse::<Uuid>()
        .map_err(|_| AppError::InternalError("Token sub maydoni UUID emas".to_string()))?;

    Ok(AuthenticatedAdmin {
        user_id,
        username: claims.username,
        role: claims.role,
        jti: claims.jti,
    })
}

/// SuperAdmin uchun (faqat SUPER_ADMIN roli)
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct AuthenticatedSuperAdmin(pub AuthenticatedAdmin);

impl FromRequest for AuthenticatedSuperAdmin {
    type Error = AppError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
        let result = AuthenticatedAdmin::from_request(req, payload).into_inner();
        ready(result.and_then(|admin| {
            if admin.role != "SUPER_ADMIN" {
                Err(AppError::Forbidden(
                    "Bu amal faqat SUPER_ADMIN uchun ruxsat etilgan".to_string(),
                ))
            } else {
                Ok(AuthenticatedSuperAdmin(admin))
            }
        }))
    }
}
