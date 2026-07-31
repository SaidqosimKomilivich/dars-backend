/// Security Layer 4: Input Validation
///
/// Qatlam: Handler/Service Layer — foydalanuvchi ma'lumotlari kelganda ishlaydi
/// Maqsad:
///   - XSS: HTML teglarini bloklash yoki escape qilish
///   - SQL Injection: SQLx parametrik so'rovlar (asosiy himoya)
///   - Path Traversal: fayl nomida '../' yoki absolute path tekshirish
///   - Maydon uzunligi: min/max tekshirish
///   - Format: email, username, slug pattern tekshirish

use regex::Regex;
use once_cell::sync::Lazy;

use crate::errors::AppError;

// Ruxsat etilgan belgilar (username uchun)
static USERNAME_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^[a-zA-Z0-9_\-\.]{3,50}$").unwrap()
});

// Email format
#[allow(dead_code)]
static EMAIL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^[a-zA-Z0-9._%+\-]+@[a-zA-Z0-9.\-]+\.[a-zA-Z]{2,}$").unwrap()
});

// Path traversal detection pattern
static PATH_TRAVERSAL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(\.\./|\.\.\\|%2e%2e%2f|%2e%2e/|\.\.%2f|%2e\.%2f)").unwrap()
});

// HTML/Script injection detection
#[allow(dead_code)]
static HTML_INJECTION_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)<\s*(script|iframe|object|embed|form|svg|link|meta|style|img[^>]+on\w+=)").unwrap()
});

pub struct Validator;

impl Validator {
    // ── Username ──────────────────────────────────────────────────────────
    pub fn username(value: &str) -> Result<(), AppError> {
        if value.is_empty() {
            return Err(AppError::BadRequest("Username bo'sh bo'lmasligi kerak".into()));
        }
        if !USERNAME_RE.is_match(value) {
            return Err(AppError::BadRequest(
                "Username faqat harf, raqam, '_', '-', '.' belgileridan iborat bo'lishi kerak (3-50 belgi)".into()
            ));
        }
        Ok(())
    }

    // ── Password ──────────────────────────────────────────────────────────
    pub fn password(value: &str) -> Result<(), AppError> {
        if value.len() < 8 {
            return Err(AppError::BadRequest(
                "Parol kamida 8 ta belgidan iborat bo'lishi kerak".into(),
            ));
        }
        if value.len() > 128 {
            return Err(AppError::BadRequest(
                "Parol 128 belgidan oshmasligi kerak".into(),
            ));
        }
        Ok(())
    }

    // ── Email ─────────────────────────────────────────────────────────────
    #[allow(dead_code)]
    pub fn email(value: &str) -> Result<(), AppError> {
        if value.len() > 255 {
            return Err(AppError::BadRequest("Email 255 belgidan oshmasligi kerak".into()));
        }
        if !EMAIL_RE.is_match(value) {
            return Err(AppError::BadRequest("Email format noto'g'ri".into()));
        }
        Ok(())
    }

    // ── Generic text field ────────────────────────────────────────────────
    #[allow(dead_code)]
    pub fn text_field(value: &str, field_name: &str, min: usize, max: usize) -> Result<(), AppError> {
        if value.len() < min {
            return Err(AppError::BadRequest(format!(
                "'{}' kamida {} ta belgi bo'lishi kerak",
                field_name, min
            )));
        }
        if value.len() > max {
            return Err(AppError::BadRequest(format!(
                "'{}' {} ta belgidan oshmasligi kerak",
                field_name, max
            )));
        }
        // HTML injection tekshirish
        if HTML_INJECTION_RE.is_match(value) {
            return Err(AppError::BadRequest(format!(
                "'{}' maydoni potensial XSS mazmunini o'z ichiga oladi",
                field_name
            )));
        }
        Ok(())
    }

    // ── File name (path traversal) ────────────────────────────────────────
    pub fn filename(name: &str) -> Result<(), AppError> {
        // Path traversal tekshirish
        if PATH_TRAVERSAL_RE.is_match(&name.to_lowercase()) {
            return Err(AppError::BadRequest(
                "Xavfli fayl nomi aniqlandi (path traversal)".into(),
            ));
        }
        // Absolute path tekshirish
        if name.starts_with('/') || name.starts_with('\\') {
            return Err(AppError::BadRequest(
                "Fayl nomi absolute path bo'lishi mumkin emas".into(),
            ));
        }
        // NULL byte injection
        if name.contains('\0') {
            return Err(AppError::BadRequest(
                "Fayl nomida null byte aniqlandi".into(),
            ));
        }
        // Uzunlik tekshirish
        if name.len() > 255 {
            return Err(AppError::BadRequest(
                "Fayl nomi 255 belgidan oshmasligi kerak".into(),
            ));
        }
        Ok(())
    }

    // ── SQL-safe: SQLx bind'dan o'tkazish shart, lekin qo'shimcha log ──
    #[allow(dead_code)]
    pub fn no_sql_keywords(value: &str) -> Result<(), AppError> {
        let lower = value.to_lowercase();
        let dangerous = ["drop ", "truncate ", "delete ", "--", "/*", "*/", "xp_", "exec("];
        for kw in &dangerous {
            if lower.contains(kw) {
                tracing::warn!("Potential SQL injection attempt: '{}'", value);
                return Err(AppError::BadRequest("Noto'g'ri belgilar aniqlandi".into()));
            }
        }
        Ok(())
    }

    /// HTML-ni xavfsiz escape qilish (DB dan chiqayotgan matnlar uchun)
    #[allow(dead_code)]
    pub fn html_escape(input: &str) -> String {
        input
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#x27;")
    }
}
