/// Secure Upload Service — Full Media Pipeline
///
/// Image Pipeline:
///   multipart bytes
///   → Magic byte validation
///   → Size check
///   → CPU-bound: WEBP convert + resize (spawn_blocking)
///   → Thumbnail generate
///   → Save original + thumbnail to disk
///   → DB: media_files + image_metadata
///
/// Video Pipeline:
///   multipart bytes
///   → Magic byte validation
///   → Size check
///   → Save raw video to disk
///   → ffprobe: metadata (duration, dimensions, codec)
///   → ffmpeg: thumbnail @ 1s (async subprocess)
///   → DB: media_files + video_metadata
///
/// No base64 anywhere — everything is raw bytes / file paths

use actix_multipart::Multipart;
use futures_util::StreamExt;
use sqlx::PgPool;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    errors::AppError,
    media::{ImageConfig, ImageProcessor, VideoProcessor},
    models::MediaFile,
    repositories::MediaRepository,
    security::{AuditAction, AuditLogger, UploadSecurity, UploadSecurityConfig, Validator},
};

pub struct UploadService;

impl UploadService {
    pub async fn process_upload(
        pool: &PgPool,
        config: &AppConfig,
        user_id: Uuid,
        ip: Option<String>,
        mut payload: Multipart,
    ) -> Result<Vec<MediaFile>, AppError> {
        let sec_config = UploadSecurityConfig::default();
        let mut uploaded_files = Vec::new();

        while let Some(item) = payload.next().await {
            let mut field = item.map_err(|e| AppError::BadRequest(e.to_string()))?;

            let content_disposition = field.content_disposition();
            let original_name = content_disposition
                .get_filename()
                .unwrap_or("upload")
                .to_string();

            // ── Path traversal tekshirish ─────────────────────────────────
            Validator::filename(&original_name)?;

            let claimed_mime = field
                .content_type()
                .map(|m| m.to_string())
                .unwrap_or_else(|| "application/octet-stream".to_string());

            // ── Raw bytes to'plash ────────────────────────────────────────
            let mut raw_bytes: Vec<u8> = Vec::new();
            while let Some(chunk) = field.next().await {
                let data = chunk.map_err(|e| AppError::BadRequest(e.to_string()))?;
                raw_bytes.extend_from_slice(&data);
                // Stream paytida max limit tekshirish (video uchun)
                if raw_bytes.len() as u64 > sec_config.max_video_size_bytes {
                    return Err(AppError::BadRequest(format!(
                        "Fayl hajmi {} MB dan oshib ketdi",
                        sec_config.max_video_size_bytes / 1024 / 1024
                    )));
                }
            }

            // ── Magic Byte va MIME tekshirish ─────────────────────────────
            let media_type = UploadSecurity::detect_media_type(&raw_bytes, &claimed_mime)?;
            UploadSecurity::check_size(raw_bytes.len() as u64, &media_type, &sec_config)?;

            // ── Subfolder yaratish ────────────────────────────────────────
            let subfolder = media_type.subfolder();
            let target_dir = format!("{}/{}", config.upload_dir, subfolder);
            tokio::fs::create_dir_all(&target_dir)
                .await
                .map_err(|e| AppError::InternalError(e.to_string()))?;

            // ── Media turiga qarab pipeline ───────────────────────────────
            let media = match media_type.as_str() {
                "IMAGE" => {
                    Self::process_image(
                        pool, config, user_id, ip.as_deref(),
                        &original_name, &claimed_mime,
                        raw_bytes, &target_dir, subfolder,
                    )
                    .await?
                }
                "VIDEO" => {
                    Self::process_video(
                        pool, config, user_id, ip.as_deref(),
                        &original_name, &claimed_mime,
                        raw_bytes, &target_dir, subfolder,
                    )
                    .await?
                }
                _ => {
                    Self::process_document(
                        pool, user_id, ip.as_deref(),
                        &original_name, &claimed_mime,
                        raw_bytes, &target_dir, subfolder,
                    )
                    .await?
                }
            };

            uploaded_files.push(media);
        }

        Ok(uploaded_files)
    }

    /// ── IMAGE: WEBP convert + thumbnail + DB ────────────────────────────
    async fn process_image(
        pool: &PgPool,
        _config: &AppConfig,
        user_id: Uuid,
        ip: Option<&str>,
        original_name: &str,
        _mime_type: &str,
        raw_bytes: Vec<u8>,
        target_dir: &str,
        subfolder: &str,
    ) -> Result<MediaFile, AppError> {
        let img_config = ImageConfig::default();

        // CPU-intensive: spawn_blocking thread-pool da ishlatish (tokio async blocklanmaydi)
        let processed = tokio::task::spawn_blocking(move || {
            ImageProcessor::process(&raw_bytes, &img_config)
        })
        .await
        .map_err(|e| AppError::InternalError(format!("Image processing join xatosi: {}", e)))?
        .map_err(|e| e)?;

        // Asosiy WEBP faylini diskga yozish
        let webp_path = format!("{}/{}", target_dir, processed.stored_name);
        let mut f = File::create(&webp_path)
            .await
            .map_err(|e| AppError::InternalError(e.to_string()))?;
        f.write_all(&processed.webp_bytes).await
            .map_err(|e| AppError::InternalError(e.to_string()))?;

        // Thumbnail diskga yozish
        let thumb_dir = format!("{}/thumbnails", target_dir);
        tokio::fs::create_dir_all(&thumb_dir).await.ok();
        let thumb_path = format!("{}/{}", thumb_dir, processed.thumbnail_name);
        if !processed.thumbnail_bytes.is_empty() {
            let mut tf = File::create(&thumb_path)
                .await
                .map_err(|e| AppError::InternalError(e.to_string()))?;
            tf.write_all(&processed.thumbnail_bytes).await.ok();
        }

        let public_url = format!("/uploads/{}/{}", subfolder, processed.stored_name);
        let thumb_public = format!("/uploads/{}/thumbnails/{}", subfolder, processed.thumbnail_name);

        // DB: media_files
        let media = MediaRepository::create(
            pool,
            original_name,
            &processed.stored_name,
            "LOCAL",
            &webp_path,
            &public_url,
            "image/webp",
            processed.webp_bytes.len() as i64,
            "IMAGE",
            Some(user_id),
        )
        .await?;

        // DB: image_metadata
        sqlx::query(
            "INSERT INTO image_metadata (media_id, width, height, thumbnail_path, alt_text)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (media_id) DO NOTHING",
        )
        .bind(media.id)
        .bind(processed.width as i32)
        .bind(processed.height as i32)
        .bind(&thumb_public)
        .bind(original_name)
        .execute(pool)
        .await?;

        // Audit log
        AuditLogger::log_async(
            pool.clone(),
            Some(user_id),
            AuditAction::FileUploaded,
            "media_files",
            Some(media.id),
            ip.map(|s| s.to_string()),
            None,
            Some(serde_json::json!({
                "original": original_name,
                "stored": processed.stored_name,
                "format": "WEBP",
                "dimensions": format!("{}x{}", processed.width, processed.height),
                "size_bytes": processed.webp_bytes.len()
            })),
        );

        tracing::info!(
            "✅ Image processed: '{}' → '{}' ({}x{}, {} bytes)",
            original_name, processed.stored_name, processed.width, processed.height,
            processed.webp_bytes.len()
        );

        Ok(media)
    }

    /// ── VIDEO: raw save + ffprobe metadata + ffmpeg thumbnail ───────────
    async fn process_video(
        pool: &PgPool,
        config: &AppConfig,
        user_id: Uuid,
        ip: Option<&str>,
        original_name: &str,
        mime_type: &str,
        raw_bytes: Vec<u8>,
        target_dir: &str,
        subfolder: &str,
    ) -> Result<MediaFile, AppError> {
        let stored_name = UploadSecurity::safe_filename(original_name);
        let storage_path = format!("{}/{}", target_dir, stored_name);
        let public_url = format!("/uploads/{}/{}", subfolder, stored_name);
        let file_size = raw_bytes.len() as i64;

        // Video faylini diskga yozish (raw bytes)
        let mut f = File::create(&storage_path)
            .await
            .map_err(|e| AppError::InternalError(e.to_string()))?;
        f.write_all(&raw_bytes).await
            .map_err(|e| AppError::InternalError(e.to_string()))?;
        drop(raw_bytes); // Xotirani bo'shatish

        // DB: media_files (metadata yozilishi uchun avval kerak)
        let media = MediaRepository::create(
            pool,
            original_name,
            &stored_name,
            "LOCAL",
            &storage_path,
            &public_url,
            mime_type,
            file_size,
            "VIDEO",
            Some(user_id),
        )
        .await?;

        // ffprobe + ffmpeg (parallel emas, ketma-ket)
        let metadata = VideoProcessor::get_metadata(&storage_path).await;
        let (thumb_name, _thumb_path) =
            VideoProcessor::generate_thumbnail(&storage_path, &config.upload_dir).await
            .unwrap_or_default();

        let thumb_public = if !thumb_name.is_empty() {
            format!("/uploads/thumbnails/{}", thumb_name)
        } else {
            String::new()
        };

        // DB: video_metadata
        let resolution = match (metadata.width, metadata.height) {
            (Some(w), Some(h)) => Some(format!("{}x{}", w, h)),
            _ => None,
        };

        sqlx::query(
            "INSERT INTO video_metadata (media_id, duration_seconds, resolution, codec, thumbnail_path)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (media_id) DO NOTHING",
        )
        .bind(media.id)
        .bind(metadata.duration_seconds)
        .bind(resolution.as_deref())
        .bind(metadata.codec.as_deref())
        .bind(if thumb_public.is_empty() { None } else { Some(thumb_public.as_str()) })
        .execute(pool)
        .await?;

        AuditLogger::log_async(
            pool.clone(),
            Some(user_id),
            AuditAction::FileUploaded,
            "media_files",
            Some(media.id),
            ip.map(|s| s.to_string()),
            None,
            Some(serde_json::json!({
                "original": original_name,
                "stored": stored_name,
                "type": "VIDEO",
                "duration_s": metadata.duration_seconds,
                "size_bytes": file_size
            })),
        );

        tracing::info!("✅ Video saved: '{}' → '{}' ({} bytes)", original_name, stored_name, file_size);
        Ok(media)
    }

    /// ── DOCUMENT: UUID rename + DB ──────────────────────────────────────
    async fn process_document(
        pool: &PgPool,
        user_id: Uuid,
        ip: Option<&str>,
        original_name: &str,
        mime_type: &str,
        raw_bytes: Vec<u8>,
        target_dir: &str,
        subfolder: &str,
    ) -> Result<MediaFile, AppError> {
        let stored_name = UploadSecurity::safe_filename(original_name);
        let storage_path = format!("{}/{}", target_dir, stored_name);
        let public_url = format!("/uploads/{}/{}", subfolder, stored_name);
        let file_size = raw_bytes.len() as i64;

        let mut f = File::create(&storage_path)
            .await
            .map_err(|e| AppError::InternalError(e.to_string()))?;
        f.write_all(&raw_bytes).await
            .map_err(|e| AppError::InternalError(e.to_string()))?;

        let media = MediaRepository::create(
            pool,
            original_name,
            &stored_name,
            "LOCAL",
            &storage_path,
            &public_url,
            mime_type,
            file_size,
            "DOCUMENT",
            Some(user_id),
        )
        .await?;

        // document_metadata
        let ext = std::path::Path::new(original_name)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_uppercase();

        sqlx::query(
            "INSERT INTO document_metadata (media_id, document_format)
             VALUES ($1, $2)
             ON CONFLICT (media_id) DO NOTHING",
        )
        .bind(media.id)
        .bind(&ext)
        .execute(pool)
        .await?;

        AuditLogger::log_async(
            pool.clone(),
            Some(user_id),
            AuditAction::FileUploaded,
            "media_files",
            Some(media.id),
            ip.map(|s| s.to_string()),
            None,
            Some(serde_json::json!({ "original": original_name, "format": ext, "size_bytes": file_size })),
        );

        tracing::info!("✅ Document saved: '{}' → '{}'", original_name, stored_name);
        Ok(media)
    }
}
