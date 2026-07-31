/// HTTP Range Streaming Handler
///
/// Video fayllari uchun RFC 7233 (HTTP Range Requests) implementatsiyasi.
///
/// Qanday ishlaydi:
///   Client → GET /api/v1/media/stream/{id}
///             Range: bytes=0-1048575
///   Server → 206 Partial Content
///             Content-Range: bytes 0-1048575/5242880
///             Content-Length: 1048576
///             Accept-Ranges: bytes
///             [raw bytes stream]
///
/// Nima uchun muhim:
///   - Browser video player <seek> imkoniyatini beradi
///   - Katta fayllar uchun xotira samarali (to'liq yuklanmaydi)
///   - Mobil qurilmalarda bandwidth tejaydi

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use std::io::SeekFrom;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use uuid::Uuid;

use crate::{errors::AppError, repositories::MediaRepository};

/// GET /api/v1/media/stream/{id}
pub async fn stream_media(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    let media_id = path.into_inner();

    // DB dan media metadata olish
    let media_files = MediaRepository::list_all(&pool).await?;
    let media = media_files
        .into_iter()
        .find(|m| m.id == media_id)
        .ok_or_else(|| AppError::NotFound("Media fayl topilmadi".to_string()))?;

    // Faqat video va dokumentlar streaming uchun
    if media.media_type != "VIDEO" && media.media_type != "DOCUMENT" {
        return Err(AppError::BadRequest(
            "Bu fayl turi streaming uchun mo'ljallanmagan".to_string(),
        ));
    }

    let file_path = &media.storage_path;

    // Faylni ochish
    let mut file = File::open(file_path)
        .await
        .map_err(|e| AppError::NotFound(format!("Fayl diskda topilmadi: {}", e)))?;

    // Fayl hajmini olish
    let file_size = tokio::fs::metadata(file_path)
        .await
        .map_err(|e| AppError::InternalError(e.to_string()))?
        .len();

    // Range headerini parse qilish
    let range_header = req.headers().get("Range").and_then(|v| v.to_str().ok());

    match range_header {
        // ── Range so'rovi mavjud (206 Partial Content) ───────────────────
        Some(range_str) => {
            let (start, end) = parse_range(range_str, file_size)?;
            let chunk_size = end - start + 1;

            // Faylning kerakli qismini o'qish
            file.seek(SeekFrom::Start(start))
                .await
                .map_err(|e| AppError::InternalError(e.to_string()))?;

            let mut buffer = vec![0u8; chunk_size as usize];
            file.read_exact(&mut buffer)
                .await
                .map_err(|e| AppError::InternalError(e.to_string()))?;

            let content_range = format!("bytes {}-{}/{}", start, end, file_size);
            let mime = media.mime_type.clone();

            Ok(HttpResponse::PartialContent()
                .insert_header(("Content-Type", mime))
                .insert_header(("Content-Range", content_range))
                .insert_header(("Content-Length", chunk_size.to_string()))
                .insert_header(("Accept-Ranges", "bytes"))
                .insert_header(("Cache-Control", "no-cache"))
                .body(buffer))
        }

        // ── Range yo'q — to'liq fayl (200 OK) ───────────────────────────
        None => {
            let mut buffer = Vec::with_capacity(file_size as usize);
            file.read_to_end(&mut buffer)
                .await
                .map_err(|e| AppError::InternalError(e.to_string()))?;

            Ok(HttpResponse::Ok()
                .insert_header(("Content-Type", media.mime_type))
                .insert_header(("Content-Length", file_size.to_string()))
                .insert_header(("Accept-Ranges", "bytes"))
                .insert_header(("Cache-Control", "public, max-age=3600"))
                .body(buffer))
        }
    }
}

/// "bytes=start-end" formatidagi Range headerini parse qilish
fn parse_range(range_str: &str, file_size: u64) -> Result<(u64, u64), AppError> {
    let range = range_str
        .strip_prefix("bytes=")
        .ok_or_else(|| AppError::BadRequest("Range header format noto'g'ri".to_string()))?;

    let parts: Vec<&str> = range.splitn(2, '-').collect();
    if parts.len() != 2 {
        return Err(AppError::BadRequest("Range header format noto'g'ri".to_string()));
    }

    let start: u64 = parts[0]
        .parse()
        .map_err(|_| AppError::BadRequest("Range start son emas".to_string()))?;

    // Agar end bo'sh bo'lsa — 2MB chunk qaytaramiz (browser friendly)
    let end = if parts[1].is_empty() {
        let chunk = 2 * 1024 * 1024; // 2 MB
        (start + chunk - 1).min(file_size - 1)
    } else {
        parts[1]
            .parse::<u64>()
            .map_err(|_| AppError::BadRequest("Range end son emas".to_string()))?
            .min(file_size - 1)
    };

    if start > end || start >= file_size {
        return Err(AppError::BadRequest(format!(
            "Range noto'g'ri: {}-{} (file size: {})",
            start, end, file_size
        )));
    }

    Ok((start, end))
}
