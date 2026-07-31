/// Video Processor
///
/// Vazifalar:
///   1. Thumbnail generation — ffmpeg CLI orqali (system dependency)
///   2. Video metadata olish — ffprobe CLI orqali
///   3. Thumbnail → WEBP format (image crate bilan)
///
/// ffmpeg system'da o'rnatilgan bo'lishi kerak:
///   Ubuntu/Debian: apt install ffmpeg
///   Docker: FROM ubuntu:22.04 → apt-get install -y ffmpeg

use tokio::process::Command;
use uuid::Uuid;

use crate::errors::AppError;

pub struct VideoMetadata {
    pub duration_seconds: Option<i32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub codec: Option<String>,
}

pub struct VideoProcessor;

impl VideoProcessor {
    /// ffprobe orqali video metadata olish
    pub async fn get_metadata(video_path: &str) -> VideoMetadata {
        let output = Command::new("ffprobe")
            .args([
                "-v", "quiet",
                "-print_format", "json",
                "-show_streams",
                video_path,
            ])
            .output()
            .await;

        match output {
            Ok(out) if out.status.success() => {
                let json: serde_json::Value =
                    serde_json::from_slice(&out.stdout).unwrap_or_default();

                let streams = json["streams"].as_array();
                let video_stream = streams
                    .and_then(|s| s.iter().find(|s| s["codec_type"] == "video"));

                VideoMetadata {
                    duration_seconds: video_stream
                        .and_then(|s| s["duration"].as_str())
                        .and_then(|d| d.parse::<f64>().ok())
                        .map(|d| d as i32),
                    width: video_stream
                        .and_then(|s| s["width"].as_u64())
                        .map(|w| w as u32),
                    height: video_stream
                        .and_then(|s| s["height"].as_u64())
                        .map(|h| h as u32),
                    codec: video_stream
                        .and_then(|s| s["codec_name"].as_str())
                        .map(|c| c.to_string()),
                }
            }
            _ => {
                tracing::warn!("ffprobe topilmadi yoki xatolik yuz berdi");
                VideoMetadata {
                    duration_seconds: None,
                    width: None,
                    height: None,
                    codec: None,
                }
            }
        }
    }

    /// ffmpeg orqali video thumbnail olish (1 soniya belgisi)
    /// Returns: (thumbnail_name, thumbnail_webp_bytes)
    pub async fn generate_thumbnail(
        video_path: &str,
        upload_dir: &str,
    ) -> Result<(String, String), AppError> {
        let thumb_uuid = Uuid::new_v4().to_string();
        let thumb_name = format!("thumb_{}.jpg", thumb_uuid);
        let thumb_dir = format!("{}/thumbnails", upload_dir);
        let thumb_path = format!("{}/{}", thumb_dir, thumb_name);

        // Thumbnail papkasini yaratish
        tokio::fs::create_dir_all(&thumb_dir)
            .await
            .map_err(|e| AppError::InternalError(e.to_string()))?;

        // ffmpeg orqali 1-soniyadan frame olish
        let status = Command::new("ffmpeg")
            .args([
                "-i", video_path,
                "-ss", "00:00:01",  // 1 soniya belgisi
                "-vframes", "1",    // faqat 1 kadr
                "-vf", "scale=640:360",  // 360p thumbnail
                "-q:v", "2",        // yuqori sifat
                "-y",               // overwrite
                &thumb_path,
            ])
            .output()
            .await
            .map_err(|e| AppError::InternalError(format!("ffmpeg ishga tushirishda xato: {}", e)))?;

        if !status.status.success() {
            let stderr = String::from_utf8_lossy(&status.stderr);
            tracing::warn!("ffmpeg thumbnail xatoligi: {}", stderr);
            // Thumbnail bo'lmasa ham davom etamiz (ixtiyoriy)
            return Ok((String::new(), String::new()));
        }

        tracing::info!("✅ Video thumbnail yaratildi: {}", thumb_path);
        Ok((thumb_name, thumb_path))
    }
}
