use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;

use crate::{
    config::AppConfig,
    errors::AppError,
    extractors::jwt::AuthenticatedAdmin,
    models::ApiResponse,
    services::UploadService,
};

pub async fn upload_files(
    pool: web::Data<PgPool>,
    config: web::Data<AppConfig>,
    req: HttpRequest,
    admin: AuthenticatedAdmin,
    payload: Multipart,
) -> Result<HttpResponse, AppError> {
    let ip = req
        .connection_info()
        .realip_remote_addr()
        .map(|s| s.to_string());

    let files = UploadService::process_upload(
        &pool,
        &config,
        admin.user_id,
        ip,
        payload,
    )
    .await?;

    Ok(HttpResponse::Created().json(ApiResponse::success(
        files,
        "Fayllar muvaffaqiyatli yuklandi",
    )))
}
