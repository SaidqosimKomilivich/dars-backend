/// Image Processor
///
/// Pipeline:
///   Input bytes (JPEG/PNG/GIF)
///   → Validate dimensions
///   → Resize to max dimensions (aspect ratio preserved)
///   → Convert to WEBP (lossy, quality 85)
///   → Generate thumbnail (320×240 WEBP)
///   → Save both files to disk
///
/// Hech qanday Base64 ishlatilmaydi — hammasi raw bytes

use image::{
    imageops::FilterType,
    DynamicImage, GenericImageView,
};
use uuid::Uuid;

use crate::errors::AppError;

pub struct ProcessedImage {
    /// Asosiy rasm (WEBP format, UUID nomi bilan)
    pub stored_name: String,
    pub webp_bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// Thumbnail (320×240 WEBP)
    pub thumbnail_name: String,
    pub thumbnail_bytes: Vec<u8>,
}

pub struct ImageConfig {
    /// Maksimal kenglik (px), bu dan katta bo'lsa kichraytiriladi
    pub max_width: u32,
    /// Maksimal balandlik (px)
    pub max_height: u32,
    /// WEBP sifati (0-100)
    pub webp_quality: f32,
    /// Thumbnail kenglik
    pub thumb_width: u32,
    /// Thumbnail balandlik
    pub thumb_height: u32,
}

impl Default for ImageConfig {
    fn default() -> Self {
        Self {
            max_width: 1920,
            max_height: 1080,
            webp_quality: 85.0,
            thumb_width: 320,
            thumb_height: 240,
        }
    }
}

pub struct ImageProcessor;

impl ImageProcessor {
    /// Raw bytes → ProcessedImage (WEBP + thumbnail)
    /// tokio::task::spawn_blocking ichida chaqirilishi kerak (CPU intensive)
    pub fn process(raw_bytes: &[u8], config: &ImageConfig) -> Result<ProcessedImage, AppError> {
        // 1. Tasvirni decode qilish
        let img = image::load_from_memory(raw_bytes)
            .map_err(|e| AppError::BadRequest(format!("Rasm o'qishda xatolik: {}", e)))?;

        // 2. Haqiqiy o'lchamlarni olish
        let (orig_width, orig_height) = img.dimensions();
        tracing::debug!("Original image: {}x{}", orig_width, orig_height);

        // 3. Resize (agar kerak bo'lsa, aspect ratio saqlab)
        let resized = if orig_width > config.max_width || orig_height > config.max_height {
            let ratio_w = config.max_width as f32 / orig_width as f32;
            let ratio_h = config.max_height as f32 / orig_height as f32;
            let ratio = ratio_w.min(ratio_h);
            let new_w = (orig_width as f32 * ratio) as u32;
            let new_h = (orig_height as f32 * ratio) as u32;
            img.resize(new_w, new_h, FilterType::Lanczos3)
        } else {
            img
        };

        let (final_w, final_h) = resized.dimensions();

        // 4. Asosiy WEBP ga convert
        let webp_bytes = Self::encode_webp(&resized, config.webp_quality)?;
        let stored_name = format!("{}.webp", Uuid::new_v4());

        // 5. Thumbnail yaratish (crop-fit usuli)
        let thumbnail = resized.thumbnail(config.thumb_width, config.thumb_height);
        let thumbnail_bytes = Self::encode_webp(&thumbnail, 75.0)?;
        let thumbnail_name = format!("thumb_{}.webp", Uuid::new_v4());

        tracing::info!(
            "Image processed: {}x{} → {}x{} WEBP ({} bytes, thumb: {} bytes)",
            orig_width, orig_height, final_w, final_h,
            webp_bytes.len(), thumbnail_bytes.len()
        );

        Ok(ProcessedImage {
            stored_name,
            webp_bytes,
            width: final_w,
            height: final_h,
            thumbnail_name,
            thumbnail_bytes,
        })
    }

    /// DynamicImage → raw WEBP bytes (webp crate orqali, no base64)
    fn encode_webp(img: &DynamicImage, quality: f32) -> Result<Vec<u8>, AppError> {
        // webp crate ishlatish
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();

        let encoder = webp::Encoder::from_rgba(rgba.as_raw(), width, height);
        let encoded = encoder.encode(quality);

        Ok(encoded.to_vec())
    }

    /// Fayldan o'lcham ma'lumotlarini olish (DB uchun)
    #[allow(dead_code)]
    pub fn get_dimensions(raw_bytes: &[u8]) -> Option<(u32, u32)> {
        image::load_from_memory(raw_bytes)
            .ok()
            .map(|img| img.dimensions())
    }
}
