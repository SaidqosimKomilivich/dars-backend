use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppError,
    models::{CreateTopicDto, Topic, TopicWithMedia},
    repositories::TopicRepository,
    utils::slugify,
};

pub struct TopicService;

impl TopicService {
    pub async fn get_all_topics(
        pool: &PgPool,
        category_id: Option<Uuid>,
    ) -> Result<Vec<Topic>, AppError> {
        TopicRepository::list_all(pool, category_id).await
    }

    pub async fn get_published_topics(
        pool: &PgPool,
        category_id: Option<Uuid>,
    ) -> Result<Vec<Topic>, AppError> {
        TopicRepository::list_published(pool, category_id).await
    }

    pub async fn get_topic_by_slug(pool: &PgPool, slug: &str) -> Result<TopicWithMedia, AppError> {
        let topic = TopicRepository::find_by_slug_with_media(pool, slug)
            .await?
            .ok_or_else(|| AppError::NotFound("Mavzu topilmadi".to_string()))?;

        // Increment views asynchronously
        let topic_id = topic.topic.id;
        let pool_clone = pool.clone();
        tokio::spawn(async move {
            let _ = TopicRepository::increment_views(&pool_clone, topic_id).await;
        });

        Ok(topic)
    }

    pub async fn create_topic(
        pool: &PgPool,
        author_id: Option<Uuid>,
        dto: CreateTopicDto,
    ) -> Result<Topic, AppError> {
        let base_slug = slugify(&dto.title);
        let unique_suffix = Uuid::new_v4().to_string()[..6].to_string();
        let slug = format!("{}-{}", base_slug, unique_suffix);

        let topic = TopicRepository::create(
            pool,
            dto.category_id,
            author_id,
            &dto.title,
            &slug,
            dto.summary.as_deref(),
            &dto.content_html,
            dto.is_published.unwrap_or(true),
            dto.display_order.unwrap_or(0),
        )
        .await?;

        if let Some(media_ids) = dto.media_ids {
            for (idx, media_id) in media_ids.iter().enumerate() {
                let _ = sqlx::query(
                    "INSERT INTO topic_media (topic_id, media_id, display_order) VALUES ($1, $2, $3)
                     ON CONFLICT DO NOTHING",
                )
                .bind(topic.id)
                .bind(media_id)
                .bind(idx as i32)
                .execute(pool)
                .await;
            }
        }

        Ok(topic)
    }

    pub async fn delete_topic(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
        let deleted = TopicRepository::delete(pool, id).await?;
        if !deleted {
            return Err(AppError::NotFound("O'chirish uchun mavzu topilmadi".to_string()));
        }
        Ok(())
    }
}
