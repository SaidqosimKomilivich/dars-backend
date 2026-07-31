use actix_web::{web, HttpResponse};
use uuid::Uuid;

use crate::{
    db::DbPool,
    errors::AppError,
    extractors::AuthenticatedAdmin,
    models::{ApiResponse, Category, CreateCategoryDto, CreateTopicDto, Topic, UpdateTopicDto, TogglePublishDto},
    utils::slugify,
};

pub async fn create_category(
    pool: web::Data<DbPool>,
    _admin: AuthenticatedAdmin,
    body: web::Json<CreateCategoryDto>,
) -> Result<HttpResponse, AppError> {
    let slug = slugify(&body.title);
    let category = sqlx::query_as::<_, Category>(
        "INSERT INTO categories (title, slug, description, display_order)
         VALUES ($1, $2, $3, $4) RETURNING *",
    )
    .bind(&body.title)
    .bind(&slug)
    .bind(&body.description)
    .bind(body.display_order.unwrap_or(0))
    .fetch_one(pool.get_ref())
    .await?;
    Ok(HttpResponse::Created().json(ApiResponse::success(category, "Fan yaratildi")))
}

pub async fn create_topic(
    pool: web::Data<DbPool>,
    _admin: AuthenticatedAdmin,
    body: web::Json<CreateTopicDto>,
) -> Result<HttpResponse, AppError> {
    let base_slug = slugify(&body.title);
    let unique_suffix = Uuid::new_v4().to_string()[..6].to_string();
    let slug = format!("{}-{}", base_slug, unique_suffix);

    let topic = sqlx::query_as::<_, Topic>(
        "INSERT INTO topics (category_id, title, slug, content_html, summary, is_published, display_order)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING *",
    )
    .bind(body.category_id)
    .bind(&body.title)
    .bind(&slug)
    .bind(&body.content_html)
    .bind(&body.summary)
    .bind(body.is_published.unwrap_or(true))
    .bind(body.display_order.unwrap_or(0))
    .fetch_one(pool.get_ref())
    .await?;

    if let Some(media_ids) = &body.media_ids {
        for (idx, media_id) in media_ids.iter().enumerate() {
            let _ = sqlx::query(
                "INSERT INTO topic_media (topic_id, media_id, display_order)
                 VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
            )
            .bind(topic.id)
            .bind(media_id)
            .bind(idx as i32)
            .execute(pool.get_ref())
            .await;
        }
    }
    Ok(HttpResponse::Created().json(ApiResponse::success(topic, "Mavzu yaratildi")))
}

pub async fn update_topic(
    pool: web::Data<DbPool>,
    _admin: AuthenticatedAdmin,
    id: web::Path<Uuid>,
    body: web::Json<UpdateTopicDto>,
) -> Result<HttpResponse, AppError> {
    let topic_id = id.into_inner();
    let existing = sqlx::query_as::<_, Topic>("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| AppError::NotFound("Mavzu topilmadi".to_string()))?;

    let title = body.title.clone().unwrap_or(existing.title.clone());
    let new_slug = if body.title.is_some() {
        format!("{}-{}", slugify(&title), &Uuid::new_v4().to_string()[..6])
    } else {
        existing.slug.clone()
    };

    let topic = sqlx::query_as::<_, Topic>(
        "UPDATE topics
         SET title=$1, slug=$2, summary=$3, content_html=$4, is_published=$5, updated_at=NOW()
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
    pool: web::Data<DbPool>,
    _admin: AuthenticatedAdmin,
    id: web::Path<Uuid>,
    body: web::Json<TogglePublishDto>,
) -> Result<HttpResponse, AppError> {
    let topic = sqlx::query_as::<_, Topic>(
        "UPDATE topics SET is_published=$1, updated_at=NOW() WHERE id=$2 RETURNING *",
    )
    .bind(body.is_published)
    .bind(id.into_inner())
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| AppError::NotFound("Mavzu topilmadi".to_string()))?;

    Ok(HttpResponse::Ok().json(ApiResponse::success(topic, "Holat yangilandi")))
}

pub async fn delete_topic(
    pool: web::Data<DbPool>,
    _admin: AuthenticatedAdmin,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let rows = sqlx::query("DELETE FROM topics WHERE id = $1")
        .bind(id.into_inner())
        .execute(pool.get_ref())
        .await?
        .rows_affected();

    if rows == 0 {
        return Err(AppError::NotFound("Mavzu topilmadi".to_string()));
    }
    Ok(HttpResponse::Ok().json(ApiResponse::<()>::ok_msg("Mavzu o'chirildi")))
}
