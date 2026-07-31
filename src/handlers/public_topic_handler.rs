use actix_web::{web, HttpResponse};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    db::DbPool,
    errors::AppError,
    models::{ApiResponse, Category, MediaFile, Topic, TopicWithMedia},
};

#[derive(Deserialize)]
pub struct TopicQuery {
    pub category_id: Option<Uuid>,
    pub search: Option<String>,
}

pub async fn get_categories(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let categories = sqlx::query_as::<_, Category>(
        "SELECT * FROM categories ORDER BY display_order ASC, title ASC",
    )
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse::success(categories, "Kategoriyalar ro'yxati")))
}

pub async fn get_topics(
    pool: web::Data<DbPool>,
    query: web::Query<TopicQuery>,
) -> Result<HttpResponse, AppError> {
    let mut sql = "SELECT * FROM topics WHERE is_published = TRUE".to_string();

    if let Some(_cat_id) = query.category_id {
        sql.push_str(" AND category_id = $1");
    }

    sql.push_str(" ORDER BY display_order ASC, created_at DESC");

    let topics = if let Some(cat_id) = query.category_id {
        sqlx::query_as::<_, Topic>(&sql)
            .bind(cat_id)
            .fetch_all(pool.get_ref())
            .await?
    } else {
        sqlx::query_as::<_, Topic>(&sql)
            .fetch_all(pool.get_ref())
            .await?
    };

    Ok(HttpResponse::Ok().json(ApiResponse::success(topics, "Mavzular ro'yxati")))
}

pub async fn get_topic_by_slug(
    pool: web::Data<DbPool>,
    slug: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let slug_str = slug.into_inner();

    let topic = sqlx::query_as::<_, Topic>(
        "SELECT * FROM topics WHERE slug = $1 AND is_published = TRUE",
    )
    .bind(&slug_str)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| AppError::NotFound("Mavzu topilmadi".to_string()))?;

    // Increment views count asynchronously
    let pool_clone = pool.clone();
    let topic_id = topic.id;
    tokio::spawn(async move {
        let _ = sqlx::query("UPDATE topics SET views_count = views_count + 1 WHERE id = $1")
            .bind(topic_id)
            .execute(pool_clone.get_ref())
            .await;
    });

    let category_name = if let Some(cat_id) = topic.category_id {
        sqlx::query_scalar::<_, String>("SELECT title FROM categories WHERE id = $1")
            .bind(cat_id)
            .fetch_optional(pool.get_ref())
            .await?
    } else {
        None
    };

    let media_files = sqlx::query_as::<_, MediaFile>(
        "SELECT m.* FROM media_files m
         JOIN topic_media tm ON tm.media_id = m.id
         WHERE tm.topic_id = $1
         ORDER BY tm.display_order ASC",
    )
    .bind(topic.id)
    .fetch_all(pool.get_ref())
    .await?;

    let result = TopicWithMedia {
        topic,
        category_name,
        media_files,
    };

    Ok(HttpResponse::Ok().json(ApiResponse::success(result, "Mavzu ma'lumotlari")))
}
