/// Auth Handlers — Login, Logout, Refresh, Me
///
/// Security Layers qo'llanilgan:
///   - Rate Limiting  : auth_rate_config() → 10 req/min per IP
///   - Brute Force    : BruteForceGuard → progressiv lockout
///   - Input Validation: Validator::username/password
///   - HttpOnly Cookie : Refresh token — JS o'qiy olmaydi
///   - Audit Logging  : barcha login/logout amallari yoziladi

use actix_web::{
    cookie::{Cookie, SameSite},
    web, HttpRequest, HttpResponse,
};
use serde::Serialize;
use sqlx::PgPool;
use time::Duration;

use crate::{
    config::AppConfig,
    errors::AppError,
    extractors::jwt::AuthenticatedAdmin,
    models::{ApiResponse, LoginDto},
    security::{
        auth_rate_config, AuditAction, AuditLogger, BruteForceGuard, BruteForceResult,
        RateLimiter, Validator,
    },
    services::{AuthService, UserService},
};

const REFRESH_COOKIE_NAME: &str = "refresh_token";

/// POST /api/v1/auth/login
pub async fn login(
    pool: web::Data<PgPool>,
    config: web::Data<AppConfig>,
    req: HttpRequest,
    dto: web::Json<LoginDto>,
) -> Result<HttpResponse, AppError> {
    let ip = req
        .connection_info()
        .realip_remote_addr()
        .unwrap_or("unknown")
        .to_string();

    let user_agent = req
        .headers()
        .get("User-Agent")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("unknown")
        .to_string();

    // ── Layer 2: Rate Limiting (IP asosida) ──────────────────────────────
    let rate_cfg = auth_rate_config();
    if let Err(retry_after) = RateLimiter::check(&ip, &rate_cfg) {
        tracing::warn!("Rate limit exceeded for IP={}", ip);
        return Ok(HttpResponse::TooManyRequests()
            .insert_header(("Retry-After", retry_after.to_string()))
            .json(ApiResponse::<()>::ok_msg(&format!(
                "Juda ko'p urinish. {} soniyadan so'ng qayta urinib ko'ring.",
                retry_after
            ))));
    }

    // ── Layer 2: Brute Force Protection (IP + username) ──────────────────
    let bf_key = format!("{}:{}", ip, dto.username.to_lowercase());
    if let BruteForceResult::Locked { retry_after_seconds } = BruteForceGuard::check(&bf_key) {
        tracing::warn!("Brute force lockout: key={}", bf_key);
        return Ok(HttpResponse::TooManyRequests()
            .insert_header(("Retry-After", retry_after_seconds.to_string()))
            .json(ApiResponse::<()>::ok_msg(&format!(
                "Hisobingiz vaqtincha bloklandi. {} soniyadan so'ng qayta urinib ko'ring.",
                retry_after_seconds
            ))));
    }

    // ── Layer 4: Input Validation ─────────────────────────────────────────
    Validator::username(&dto.username)?;
    Validator::password(&dto.password)?;

    // ── Auth Service ──────────────────────────────────────────────────────
    let result = AuthService::login(&pool, &config, dto.into_inner(), Some(&ip)).await;

    match result {
        Err(e) => {
            // Muvaffaqiyatsiz login — brute force counter oshirish
            BruteForceGuard::record_failure(&bf_key);

            // Audit log (async — bloklash yo'q)
            AuditLogger::log_async(
                (**pool).clone(),
                None,
                AuditAction::LoginFailed,
                "users",
                None,
                Some(ip.clone()),
                Some(user_agent),
                Some(serde_json::json!({ "ip": ip, "reason": e.to_string() })),
            );
            Err(e)
        }
        Ok(tokens) => {
            // Muvaffaqiyatli login — counter tozalash
            BruteForceGuard::record_success(&bf_key);

            // Audit log
            AuditLogger::log_async(
                (**pool).clone(),
                Some(tokens.user.id),
                AuditAction::Login,
                "users",
                Some(tokens.user.id),
                Some(ip.clone()),
                Some(user_agent),
                None,
            );

            // Refresh token → HttpOnly Secure Cookie
            let cookie = Cookie::build(REFRESH_COOKIE_NAME, &tokens.refresh_token)
                .path("/api/v1/auth")
                .http_only(true)
                .secure(config.is_production)
                .same_site(SameSite::Strict)
                .max_age(Duration::days(7))
                .finish();

            Ok(HttpResponse::Ok()
                .cookie(cookie)
                .json(ApiResponse::success(
                    LoginResponse {
                        access_token: tokens.access_token,
                        token_type: "Bearer".to_string(),
                        expires_in: 900,
                        user: UserInfo {
                            id: tokens.user.id.to_string(),
                            username: tokens.user.username,
                            full_name: tokens.user.full_name,
                            role: "ADMIN".to_string(),
                        },
                    },
                    "Tizimga muvaffaqiyatli kirildi",
                )))
        }
    }
}

/// POST /api/v1/auth/refresh
pub async fn refresh(
    pool: web::Data<PgPool>,
    config: web::Data<AppConfig>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    let ip = req
        .connection_info()
        .realip_remote_addr()
        .unwrap_or("unknown")
        .to_string();

    // ── Rate Limiting ─────────────────────────────────────────────────────
    let rate_cfg = auth_rate_config();
    if let Err(retry_after) = RateLimiter::check(&format!("refresh:{}", ip), &rate_cfg) {
        return Ok(HttpResponse::TooManyRequests()
            .insert_header(("Retry-After", retry_after.to_string()))
            .json(ApiResponse::<()>::ok_msg("Juda ko'p refresh urinish")));
    }

    let refresh_token = req
        .cookie(REFRESH_COOKIE_NAME)
        .ok_or_else(|| AppError::Unauthorized("Refresh token cookie topilmadi".to_string()))?;

    let result = AuthService::refresh(&pool, &config, refresh_token.value()).await?;
    let parts: Vec<&str> = result.splitn(2, '|').collect();

    if parts.len() != 2 {
        return Err(AppError::InternalError("Token refresh xatosi".to_string()));
    }

    let new_cookie = Cookie::build(REFRESH_COOKIE_NAME, parts[1])
        .path("/api/v1/auth")
        .http_only(true)
        .secure(config.is_production)
        .same_site(SameSite::Strict)
        .max_age(Duration::days(7))
        .finish();

    Ok(HttpResponse::Ok().cookie(new_cookie).json(ApiResponse::success(
        RefreshResponse {
            access_token: parts[0].to_string(),
            token_type: "Bearer".to_string(),
            expires_in: 900,
        },
        "Access token yangilandi",
    )))
}

/// POST /api/v1/auth/logout
pub async fn logout(
    pool: web::Data<PgPool>,
    config: web::Data<AppConfig>,
    req: HttpRequest,
    admin: AuthenticatedAdmin,
) -> Result<HttpResponse, AppError> {
    let ip = req
        .connection_info()
        .realip_remote_addr()
        .map(|s| s.to_string());

    let access_token = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .unwrap_or("");

    let refresh_cookie_value = req
        .cookie(REFRESH_COOKIE_NAME)
        .map(|c| c.value().to_string());

    AuthService::logout(
        &pool,
        &config,
        access_token,
        refresh_cookie_value.as_deref(),
    )
    .await?;

    // Audit log
    AuditLogger::log_async(
        (**pool).clone(),
        Some(admin.user_id),
        AuditAction::Logout,
        "users",
        Some(admin.user_id),
        ip,
        None,
        None,
    );

    let expired_cookie = Cookie::build(REFRESH_COOKIE_NAME, "")
        .path("/api/v1/auth")
        .http_only(true)
        .max_age(Duration::seconds(0))
        .finish();

    Ok(HttpResponse::Ok()
        .cookie(expired_cookie)
        .json(ApiResponse::<()>::ok_msg("Tizimdan muvaffaqiyatli chiqildi")))
}

/// GET /api/v1/auth/me
pub async fn me(
    pool: web::Data<PgPool>,
    admin: AuthenticatedAdmin,
) -> Result<HttpResponse, AppError> {
    let user = UserService::get_user_by_id(&pool, admin.user_id).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(user, "Admin profili")))
}

// ─── Response DTOs ────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct LoginResponse {
    access_token: String,
    token_type: String,
    expires_in: u32,
    user: UserInfo,
}

#[derive(Serialize)]
struct UserInfo {
    id: String,
    username: String,
    full_name: String,
    role: String,
}

#[derive(Serialize)]
struct RefreshResponse {
    access_token: String,
    token_type: String,
    expires_in: u32,
}
