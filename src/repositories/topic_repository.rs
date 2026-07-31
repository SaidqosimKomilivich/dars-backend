use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppError,
    models::{MediaFile, Topic, TopicWithMedia},
};

pub struct TopicRepository;

impl TopicRepository {
    pub async fn list_all(pool: &PgPool, category_id: Option<Uuid>) -> Result<Vec<Topic>, AppError> {
        let mut sql = "SELECT * FROM topics".to_string();
        if category_id.is_some() {
            sql.push_str(" WHERE category_id = $1");
        }
        sql.push_str(" ORDER BY display_order ASC, created_at DESC");

        let topics = if let Some(cat_id) = category_id {
            sqlx::query_as::<_, Topic>(&sql)
                .bind(cat_id)
                .fetch_all(pool)
                .await?
        } else {
            sqlx::query_as::<_, Topic>(&sql)
                .fetch_all(pool)
                .await?
        };

        Ok(topics)
    }

    pub async fn list_published(pool: &PgPool, category_id: Option<Uuid>) -> Result<Vec<Topic>, AppError> {
        let mut sql = "SELECT * FROM topics WHERE is_published = TRUE".to_string();

        if category_id.is_some() {
            sql.push_str(" AND category_id = $1");
        }

        sql.push_str(" ORDER BY display_order ASC, created_at DESC");

        let topics = if let Some(cat_id) = category_id {
            sqlx::query_as::<_, Topic>(&sql)
                .bind(cat_id)
                .fetch_all(pool)
                .await?
        } else {
            sqlx::query_as::<_, Topic>(&sql)
                .fetch_all(pool)
                .await?
        };

        Ok(topics)
    }

    pub async fn find_by_slug_with_media(pool: &PgPool, slug: &str) -> Result<Option<TopicWithMedia>, AppError> {
        let topic = sqlx::query_as::<_, Topic>("SELECT * FROM topics WHERE slug = $1 AND is_published = TRUE")
            .bind(slug)
            .fetch_optional(pool)
            .await?;

        if let Some(t) = topic {
            let category_name = if let Some(cat_id) = t.category_id {
                sqlx::query_scalar::<_, String>("SELECT title FROM categories WHERE id = $1")
                    .bind(cat_id)
                    .fetch_optional(pool)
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
            .bind(t.id)
            .fetch_all(pool)
            .await?;

            Ok(Some(TopicWithMedia {
                topic: t,
                category_name,
                media_files,
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn increment_views(pool: &PgPool, topic_id: Uuid) -> Result<(), AppError> {
        sqlx::query("UPDATE topics SET views_count = views_count + 1 WHERE id = $1")
            .bind(topic_id)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn create(
        pool: &PgPool,
        category_id: Option<Uuid>,
        author_id: Option<Uuid>,
        title: &str,
        slug: &str,
        summary: Option<&str>,
        content_html: &str,
        is_published: bool,
        display_order: i32,
    ) -> Result<Topic, AppError> {
        let topic = sqlx::query_as::<_, Topic>(
            "INSERT INTO topics (category_id, author_id, title, slug, summary, content_html, is_published, display_order)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             RETURNING *",
        )
        .bind(category_id)
        .bind(author_id)
        .bind(title)
        .bind(slug)
        .bind(summary)
        .bind(content_html)
        .bind(is_published)
        .bind(display_order)
        .fetch_one(pool)
        .await?;

        Ok(topic)
    }

    pub async fn delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
        let rows = sqlx::query("DELETE FROM topics WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?
            .rows_affected();
        Ok(rows > 0)
    }
}
