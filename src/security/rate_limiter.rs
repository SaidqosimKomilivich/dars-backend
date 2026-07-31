/// Security Layer 2: Rate Limiter (per-IP)
///
/// Qatlam: HTTP Middleware — har bir request kelganda ishlaydi
/// Maqsad: API flooding va DoS hujumlarini oldini olish
///
/// Algoritm: Fixed Window Counter
///   - Har IP uchun: (request_count, window_reset_time)
///   - Window o'tgandan so'ng counter reset bo'ladi
///   - Limitdan oshilsa: 429 Too Many Requests

use chrono::{DateTime, Duration, Utc};
use dashmap::DashMap;
use once_cell::sync::Lazy;

#[derive(Debug, Clone)]
struct RateWindow {
    count: u32,
    window_start: DateTime<Utc>,
}

/// Global IP → RateWindow store
static RATE_STORE: Lazy<DashMap<String, RateWindow>> = Lazy::new(DashMap::new);

pub struct RateLimiter;

pub struct RateLimitConfig {
    /// Har window davomida ruxsat etilgan max so'rovlar soni
    pub max_requests: u32,
    /// Window davomiyligi (soniyalarda)
    pub window_seconds: i64,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            max_requests: 100,
            window_seconds: 60,
        }
    }
}

impl RateLimiter {
    /// IP uchun rate limit tekshirish
    /// Returns: Ok(remaining) yoki Err(retry_after_seconds)
    pub fn check(ip: &str, config: &RateLimitConfig) -> Result<u32, u64> {
        let now = Utc::now();
        let window_duration = Duration::seconds(config.window_seconds);

        let mut entry = RATE_STORE
            .entry(ip.to_string())
            .or_insert(RateWindow {
                count: 0,
                window_start: now,
            });

        // Window o'tganmi? Reset qilish
        if now - entry.window_start > window_duration {
            entry.count = 0;
            entry.window_start = now;
        }

        entry.count += 1;

        if entry.count > config.max_requests {
            let retry_after = (entry.window_start + window_duration - now)
                .num_seconds()
                .max(1) as u64;
            return Err(retry_after);
        }

        Ok(config.max_requests - entry.count)
    }

    /// Eskirgan IP yozuvlarini tozalash (background task uchun)
    pub fn cleanup(window_seconds: i64) {
        let cutoff = Utc::now() - Duration::seconds(window_seconds * 2);
        RATE_STORE.retain(|_, v| v.window_start > cutoff);
    }
}

/// Auth endpointlar uchun qatʼiyroq konfiguratsiya
pub fn auth_rate_config() -> RateLimitConfig {
    RateLimitConfig {
        max_requests: 10,  // 10 ta so'rov
        window_seconds: 60, // har 1 daqiqada
    }
}

/// Public API uchun standart konfiguratsiya
#[allow(dead_code)]
pub fn public_rate_config() -> RateLimitConfig {
    RateLimitConfig {
        max_requests: 200,
        window_seconds: 60,
    }
}

/// Admin API uchun konfiguratsiya
#[allow(dead_code)]
pub fn admin_rate_config() -> RateLimitConfig {
    RateLimitConfig {
        max_requests: 60,
        window_seconds: 60,
    }
}
