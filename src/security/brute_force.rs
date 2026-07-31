/// Security Layer 2: Brute Force Protection (Login Attempts)
///
/// Qatlam: Service Layer — faqat /auth/login endpointida ishlaydi
/// Maqsad: Parol taxminlash hujumlarini bloklash
///
/// Mexanizm:
///   - Har IP/username uchun urinishlar soni hisoblanadi
///   - 5 muvaffaqiyatsiz urinishdan so'ng: progressiv lockout
///   - 5  fail → 5 daqiqa bloklash
///   - 10 fail → 30 daqiqa bloklash
///   - 20 fail → 24 soat bloklash

use chrono::{DateTime, Duration, Utc};
use dashmap::DashMap;
use once_cell::sync::Lazy;

#[derive(Debug, Clone)]
struct LoginAttempt {
    count: u32,
    first_attempt: DateTime<Utc>,
    locked_until: Option<DateTime<Utc>>,
}

static LOGIN_ATTEMPTS: Lazy<DashMap<String, LoginAttempt>> = Lazy::new(DashMap::new);

pub struct BruteForceGuard;

pub enum BruteForceResult {
    Allowed,
    Locked { retry_after_seconds: i64 },
}

impl BruteForceGuard {
    /// Login urinishidan oldin tekshirish
    pub fn check(key: &str) -> BruteForceResult {
        if let Some(entry) = LOGIN_ATTEMPTS.get(key) {
            if let Some(locked_until) = entry.locked_until {
                let remaining = (locked_until - Utc::now()).num_seconds();
                if remaining > 0 {
                    return BruteForceResult::Locked {
                        retry_after_seconds: remaining,
                    };
                }
            }
        }
        BruteForceResult::Allowed
    }

    /// Muvaffaqiyatsiz login — counter oshirish va lockout hisoblash
    pub fn record_failure(key: &str) {
        let now = Utc::now();

        let mut entry = LOGIN_ATTEMPTS
            .entry(key.to_string())
            .or_insert(LoginAttempt {
                count: 0,
                first_attempt: now,
                locked_until: None,
            });

        // Agar birinchi urinishdan 24 soat o'tgan bo'lsa — reset
        if now - entry.first_attempt > Duration::hours(24) {
            entry.count = 0;
            entry.first_attempt = now;
            entry.locked_until = None;
        }

        entry.count += 1;

        // Progressiv lockout
        entry.locked_until = match entry.count {
            5..=9   => Some(now + Duration::minutes(5)),
            10..=19 => Some(now + Duration::minutes(30)),
            20..    => Some(now + Duration::hours(24)),
            _       => None,
        };

        tracing::warn!(
            "🔴 Failed login attempt #{} for key='{}'. Locked until: {:?}",
            entry.count,
            key,
            entry.locked_until
        );
    }

    /// Muvaffaqiyatli login — counterni tozalash
    pub fn record_success(key: &str) {
        LOGIN_ATTEMPTS.remove(key);
    }

    /// Eskirgan yozuvlarni tozalash
    pub fn cleanup() {
        let cutoff = Utc::now() - Duration::hours(25);
        LOGIN_ATTEMPTS.retain(|_, v| v.first_attempt > cutoff);
    }
}
