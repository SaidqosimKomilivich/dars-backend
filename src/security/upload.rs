/// Security Layer 5: Upload Security
///
/// Qatlam: Service Layer — fayl yuklash operatsiyasida ishlaydi
/// Maqsad:
///   1. MIME type tekshirish (Content-Type headeriga ishonmaslik)
///   2. Magic byte tekshirish (faylning haqiqiy formatini aniqlash)
///   3. Fayl hajmi cheklash (DDoS va disk to'lib ketishidan himoya)
///   4. UUID fayl nomlash (Path traversal, OverWrite hujumlaridan himoya)
///   5. Ruxsat etilgan kengaytmalar ro'yxati
///   6. SVG fayli tekshirish (SVG ichida JS bo'lishi mumkin)

use uuid::Uuid;

use crate::errors::AppError;

/// Ruxsat etilgan fayl turlar
#[derive(Debug, Clone, PartialEq)]
pub enum AllowedMediaType {
    Image,
    Video,
    Document,
}

impl AllowedMediaType {
    pub fn as_str(&self) -> &'static str {
        match self {
            AllowedMediaType::Image    => "IMAGE",
            AllowedMediaType::Video    => "VIDEO",
            AllowedMediaType::Document => "DOCUMENT",
        }
    }
    pub fn subfolder(&self) -> &'static str {
        match self {
            AllowedMediaType::Image    => "images",
            AllowedMediaType::Video    => "videos",
            AllowedMediaType::Document => "documents",
        }
    }
}

pub struct UploadSecurityConfig {
    pub max_image_size_bytes: u64,    // default: 10 MB
    pub max_video_size_bytes: u64,    // default: 500 MB
    pub max_document_size_bytes: u64, // default: 50 MB
}

impl Default for UploadSecurityConfig {
    fn default() -> Self {
        Self {
            max_image_size_bytes:    10  * 1024 * 1024,
            max_video_size_bytes:    500 * 1024 * 1024,
            max_document_size_bytes: 50  * 1024 * 1024,
        }
    }
}

pub struct UploadSecurity;

impl UploadSecurity {
    /// Magic bytes tekshirish va media tur aniqlash
    pub fn detect_media_type(
        bytes: &[u8],
        claimed_mime: &str,
    ) -> Result<AllowedMediaType, AppError> {
        // Minimum hajm tekshirish
        if bytes.len() < 4 {
            return Err(AppError::BadRequest("Fayl juda kichik yoki bo'sh".into()));
        }

        // ── Rasm turlarini magic byte tekshirish ─────────────────────────
        if Self::is_jpeg(bytes)
            || Self::is_png(bytes)
            || Self::is_gif(bytes)
            || Self::is_webp(bytes)
        {
            // SVG emasligini tekshirish (HTML/JS inject xavfi bor)
            return Ok(AllowedMediaType::Image);
        }

        // ── Video turlarini magic byte tekshirish ────────────────────────
        if Self::is_mp4(bytes) || Self::is_webm(bytes) || Self::is_avi(bytes) {
            return Ok(AllowedMediaType::Video);
        }

        // ── Hujjat turlarini magic byte tekshirish ───────────────────────
        if Self::is_pdf(bytes) || Self::is_docx(bytes) {
            return Ok(AllowedMediaType::Document);
        }

        // MIME dan fallback (ishonchsiz, lekin oxirgi variant)
        tracing::warn!(
            "Magic bytes muvaffaqiyatsiz, MIME dan foydalanilmoqda: '{}'",
            claimed_mime
        );
        Err(AppError::BadRequest(format!(
            "Fayl turi ruxsat etilmagan. Qabul qilinadigan: JPEG, PNG, GIF, WEBP, MP4, WEBM, PDF, DOCX. \
             Aniqlangan MIME: '{}'",
            claimed_mime
        )))
    }

    /// Fayl hajmini tekshirish
    pub fn check_size(
        size_bytes: u64,
        media_type: &AllowedMediaType,
        config: &UploadSecurityConfig,
    ) -> Result<(), AppError> {
        let max = match media_type {
            AllowedMediaType::Image    => config.max_image_size_bytes,
            AllowedMediaType::Video    => config.max_video_size_bytes,
            AllowedMediaType::Document => config.max_document_size_bytes,
        };
        if size_bytes > max {
            return Err(AppError::BadRequest(format!(
                "Fayl hajmi juda katta. Maksimum: {} MB, yuborilgan: {} MB",
                max / 1024 / 1024,
                size_bytes / 1024 / 1024
            )));
        }
        Ok(())
    }

    /// UUID asosida xavfsiz fayl nomi yaratish
    /// Original nomdan faqat kengaytma olinadi, qolgan qism UUID bilan almashtiriladi
    pub fn safe_filename(original_name: &str) -> String {
        let ext = std::path::Path::new(original_name)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        // Ruxsat etilgan kengaytmalar
        let safe_ext = match ext.as_str() {
            "jpg" | "jpeg" => "jpg",
            "png"          => "png",
            "gif"          => "gif",
            "webp"         => "webp",
            "mp4"          => "mp4",
            "webm"         => "webm",
            "avi"          => "avi",
            "pdf"          => "pdf",
            "docx"         => "docx",
            _              => "bin", // Noma'lum kengaytma
        };

        format!("{}.{}", Uuid::new_v4(), safe_ext)
    }

    // ── Magic Byte Detection Helpers ─────────────────────────────────────

    fn is_jpeg(b: &[u8]) -> bool {
        b.starts_with(&[0xFF, 0xD8, 0xFF])
    }

    fn is_png(b: &[u8]) -> bool {
        b.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A])
    }

    fn is_gif(b: &[u8]) -> bool {
        b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a")
    }

    fn is_webp(b: &[u8]) -> bool {
        b.len() >= 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP"
    }

    fn is_mp4(b: &[u8]) -> bool {
        b.len() >= 8 && (&b[4..8] == b"ftyp" || &b[4..8] == b"mdat")
    }

    fn is_webm(b: &[u8]) -> bool {
        b.starts_with(&[0x1A, 0x45, 0xDF, 0xA3])
    }

    fn is_avi(b: &[u8]) -> bool {
        b.len() >= 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"AVI "
    }

    fn is_pdf(b: &[u8]) -> bool {
        b.starts_with(b"%PDF")
    }

    fn is_docx(b: &[u8]) -> bool {
        // DOCX = ZIP archive (PK magic bytes)
        b.starts_with(&[0x50, 0x4B, 0x03, 0x04])
    }
}
