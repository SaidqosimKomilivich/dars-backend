/// In-Memory Token Blacklist
///
/// Muddati tugamagan ammo bekor qilingan JWT tokenlarni saqlaydi.
/// DashMap — thread-safe HashMap, tokio async bilan ishlaydi.
///
/// Production uchun: Redis ga migratsiya qiling (multi-instance uchun)

use chrono::{DateTime, Utc};
use dashmap::DashMap;
use once_cell::sync::Lazy;
use uuid::Uuid;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct BlacklistedToken {
    pub jti: String,
    pub user_id: Uuid,
    pub expires_at: DateTime<Utc>,
}

/// Global in-memory blacklist store
static BLACKLIST: Lazy<DashMap<String, BlacklistedToken>> = Lazy::new(DashMap::new);

pub struct TokenBlacklist;

impl TokenBlacklist {
    /// Tokenni blacklistga qo'shish (logout yoki token rotation paytida)
    pub fn revoke(jti: &str, user_id: Uuid, expires_at: DateTime<Utc>) {
        BLACKLIST.insert(
            jti.to_string(),
            BlacklistedToken {
                jti: jti.to_string(),
                user_id,
                expires_at,
            },
        );
    }

    /// Token blacklistda bormi yoki yo'qmi tekshirish
    pub fn is_revoked(jti: &str) -> bool {
        if let Some(entry) = BLACKLIST.get(jti) {
            if entry.expires_at > Utc::now() {
                return true; // Hali muddati tugamagan, lekin bekor qilingan
            }
        }
        false
    }

    /// Muddati tugagan yozuvlarni tozalash (background task uchun)
    pub fn cleanup_expired() {
        let now = Utc::now();
        BLACKLIST.retain(|_, v| v.expires_at > now);
        tracing::debug!("Token blacklist cleaned up. Remaining: {}", BLACKLIST.len());
    }

    /// Ma'lum foydalanuvchining barcha tokenlarini bekor qilish (password change paytida)
    #[allow(dead_code)]
    pub fn revoke_all_for_user(user_id: Uuid) {
        BLACKLIST.retain(|_, v| v.user_id != user_id);
    }
}
