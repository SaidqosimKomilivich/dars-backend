use sqlx::PgPool;
use uuid::Uuid;

use crate::{errors::AppError, models::MediaFile};

pub struct MediaRepository;

impl MediaRepository {
    pub async fn create(
        pool: &PgPool,
        original_name: &str,
        stored_name: &str,
        storage_driver: &str,
        storage_path: &str,
        public_url: &str,
        mime_type: &str,
        file_size: i64,
        media_type: &str,
        uploaded_by: Option<Uuid>,
    ) -> Result<MediaFile, AppError> {
        let media = sqlx::query_as::<_, MediaFile>(
            "INSERT INTO media_files (original_name, stored_name, storage_driver, storage_path, public_url, mime_type, file_size, media_type, uploaded_by)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
             RETURNING *",
        )
        .bind(original_name)
        .bind(stored_name)
        .bind(storage_driver)
        .bind(storage_path)
        .bind(public_url)
        .bind(mime_type)
        .bind(file_size)
        .bind(media_type)
        .bind(uploaded_by)
        .fetch_one(pool)
        .await?;

        Ok(media)
    }

    pub async fn list_all(pool: &PgPool) -> Result<Vec<MediaFile>, AppError> {
        let files = sqlx::query_as::<_, MediaFile>("SELECT * FROM media_files ORDER BY uploaded_at DESC")
            .fetch_all(pool)
            .await?;
        Ok(files)
    }

    pub async fn delete(pool: &PgPool, id: Uuid) -> Result<Option<MediaFile>, AppError> {
        let media = sqlx::query_as::<_, MediaFile>("DELETE FROM media_files WHERE id = $1 RETURNING *")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        Ok(media)
    }
}
