use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppError,
    extractors::jwt::AuthenticatedAdmin,
    media::stream_media,
    models::ApiResponse,
    security::{AuditAction, AuditLogger},
    services::MediaService,
};

/// GET /api/v1/admin/media — Media fayllar ro'yxati
pub async fn list_media(
    pool: web::Data<PgPool>,
    _admin: AuthenticatedAdmin,
) -> Result<HttpResponse, AppError> {
    let files = MediaService::list_all_media(&pool).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(files, "Media fayllar")))
}

/// DELETE /api/v1/admin/media/{id} — Media faylni o'chirish
pub async fn delete_media(
    pool: web::Data<PgPool>,
    admin: AuthenticatedAdmin,
    req: HttpRequest,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
    let media_id = path.into_inner();

    let media = MediaService::delete_media(&pool, media_id).await?;

    AuditLogger::log_async(
        (**pool).clone(),
        Some(admin.user_id),
        AuditAction::FileDeleted,
        "media_files",
        Some(media_id),
        ip,
        None,
        Some(serde_json::json!({ "stored_name": media.stored_name, "type": media.media_type })),
    );

    Ok(HttpResponse::Ok().json(ApiResponse::success(media, "Fayl muvaffaqiyatli o'chirildi")))
}

/// GET /api/v1/media/stream/{id} — HTTP Range streaming (video/dokument)
/// Bu endpoint PUBLIC — login talab qilinmaydi
pub async fn stream_video(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    stream_media(pool, path, req).await
}
