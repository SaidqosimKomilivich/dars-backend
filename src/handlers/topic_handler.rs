use actix_web::{web, HttpResponse};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppError,
    extractors::jwt::AuthenticatedAdmin,
    models::{ApiResponse, CreateTopicDto, Topic, UpdateTopicDto, TogglePublishDto},
    services::TopicService,
};

#[derive(Deserialize)]
pub struct TopicQuery {
    pub category_id: Option<Uuid>,
}

pub async fn list_public_topics(
    pool: web::Data<PgPool>,
    query: web::Query<TopicQuery>,
) -> Result<HttpResponse, AppError> {
    let topics = TopicService::get_published_topics(&pool, query.category_id).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(topics, "Mavzular")))
}

pub async fn list_admin_topics(
    pool: web::Data<PgPool>,
    _admin: AuthenticatedAdmin,
    query: web::Query<TopicQuery>,
) -> Result<HttpResponse, AppError> {
    let topics = TopicService::get_all_topics(&pool, query.category_id).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(topics, "Barcha mavzular")))
}

pub async fn get_public_topic_by_slug(
    pool: web::Data<PgPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let topic = TopicService::get_topic_by_slug(&pool, &path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(topic, "Mavzu tafsiloti")))
}

pub async fn create_topic(
    pool: web::Data<PgPool>,
    admin: AuthenticatedAdmin,
    dto: web::Json<CreateTopicDto>,
) -> Result<HttpResponse, AppError> {
    let topic = TopicService::create_topic(&pool, Some(admin.user_id), dto.into_inner()).await?;
    Ok(HttpResponse::Created().json(ApiResponse::success(topic, "Mavzu yaratildi")))
}

pub async fn update_topic(
    pool: web::Data<PgPool>,
    _admin: AuthenticatedAdmin,
    path: web::Path<Uuid>,
    body: web::Json<UpdateTopicDto>,
) -> Result<HttpResponse, AppError> {
    let topic_id = path.into_inner();
    let existing = sqlx::query_as::<_, Topic>("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| AppError::NotFound("Mavzu topilmadi".to_string()))?;

    let title = body.title.clone().unwrap_or(existing.title.clone());
    let new_slug = if body.title.is_some() {
        format!("{}-{}", crate::utils::slugify(&title), &Uuid::new_v4().to_string()[..6])
    } else {
        existing.slug.clone()
    };

    let topic = sqlx::query_as::<_, Topic>(
        "UPDATE topics SET title=$1, slug=$2, summary=$3, content_html=$4, is_published=$5, updated_at=NOW()
         WHERE id=$6 RETURNING *",
    )
    .bind(&title)
    .bind(&new_slug)
    .bind(body.summary.as_ref().or(existing.summary.as_ref()))
    .bind(body.content_html.as_deref().unwrap_or(&existing.content_html))
    .bind(body.is_published.unwrap_or(existing.is_published))
    .bind(topic_id)
    .fetch_one(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse::success(topic, "Mavzu yangilandi")))
}

pub async fn toggle_topic_publish(
    pool: web::Data<PgPool>,
    _admin: AuthenticatedAdmin,
    path: web::Path<Uuid>,
    body: web::Json<TogglePublishDto>,
) -> Result<HttpResponse, AppError> {
    let topic = sqlx::query_as::<_, Topic>(
        "UPDATE topics SET is_published=$1, updated_at=NOW() WHERE id=$2 RETURNING *",
    )
    .bind(body.is_published)
    .bind(path.into_inner())
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| AppError::NotFound("Mavzu topilmadi".to_string()))?;

    Ok(HttpResponse::Ok().json(ApiResponse::success(topic, "Holat yangilandi")))
}

pub async fn delete_topic(
    pool: web::Data<PgPool>,
    _admin: AuthenticatedAdmin,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    TopicService::delete_topic(&pool, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::<()>::ok_msg("Mavzu o'chirildi")))
}
