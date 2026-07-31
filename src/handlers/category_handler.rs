use actix_web::{web, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppError,
    extractors::jwt::AuthenticatedAdmin,
    models::{ApiResponse, CreateCategoryDto, UpdateCategoryDto},
    services::CategoryService,
};

pub async fn list_public_categories(pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    let categories = CategoryService::get_all_categories(&pool).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(categories, "Kategoriyalar")))
}

pub async fn create_category(
    pool: web::Data<PgPool>,
    _admin: AuthenticatedAdmin,
    dto: web::Json<CreateCategoryDto>,
) -> Result<HttpResponse, AppError> {
    let category = CategoryService::create_category(&pool, dto.into_inner()).await?;
    Ok(HttpResponse::Created().json(ApiResponse::success(category, "Fan yaratildi")))
}

pub async fn update_category(
    pool: web::Data<PgPool>,
    _admin: AuthenticatedAdmin,
    path: web::Path<Uuid>,
    dto: web::Json<UpdateCategoryDto>,
) -> Result<HttpResponse, AppError> {
    let category = CategoryService::update_category(&pool, path.into_inner(), dto.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(category, "Fan ma'lumotlari yangilandi")))
}

pub async fn delete_category(
    pool: web::Data<PgPool>,
    _admin: AuthenticatedAdmin,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    CategoryService::delete_category(&pool, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::<()>::ok_msg("Fan o'chirildi")))
}
