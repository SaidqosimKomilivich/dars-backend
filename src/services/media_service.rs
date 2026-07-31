use sqlx::PgPool;
use uuid::Uuid;

use crate::{errors::AppError, models::MediaFile, repositories::MediaRepository};

pub struct MediaService;

impl MediaService {
    pub async fn list_all_media(pool: &PgPool) -> Result<Vec<MediaFile>, AppError> {
        MediaRepository::list_all(pool).await
    }

    pub async fn delete_media(pool: &PgPool, id: Uuid) -> Result<MediaFile, AppError> {
        let media = MediaRepository::delete(pool, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Fayl topilmadi".to_string()))?;

        // Delete file from disk asynchronously
        let file_path = media.storage_path.clone();
        tokio::spawn(async move {
            let _ = tokio::fs::remove_file(file_path).await;
        });

        Ok(media)
    }
}
