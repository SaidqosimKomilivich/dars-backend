use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::time::Duration;

use crate::errors::AppError;

pub mod seeder;
pub use seeder::seed_default_admin;

pub type DbPool = PgPool;

/// DATABASE_URL dan faqat DB nomini olib, qolgan qismini qaytaradi.
/// Masalan: "postgres://user:pass@host:5432/mydb" → "postgres://user:pass@host:5432/postgres"
fn make_admin_url(database_url: &str) -> (String, String) {
    if let Some(pos) = database_url.rfind('/') {
        let db_name = &database_url[pos + 1..];
        let admin_url = format!("{}/postgres", &database_url[..pos]);
        (admin_url, db_name.to_string())
    } else {
        (database_url.to_string(), String::new())
    }
}

/// Baza mavjud bo'lmasa avtomatik yaratadi, keyin asosiy pool qaytaradi.
pub async fn create_db_pool(database_url: &str) -> Result<DbPool, AppError> {
    let (admin_url, db_name) = make_admin_url(database_url);

    if !db_name.is_empty() {
        // 1. "postgres" bazasiga vaqtinchalik ulanish
        match sqlx::postgres::PgPoolOptions::new()
            .max_connections(2)
            .acquire_timeout(Duration::from_secs(5))
            .connect(&admin_url)
            .await
        {
            Ok(admin_pool) => {
                // 2. Baza mavjudligini tekshirish
                let exists: bool = sqlx::query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM pg_database WHERE datname = $1)",
                )
                .bind(&db_name)
                .fetch_one(&admin_pool)
                .await
                .unwrap_or(false);

                if !exists {
                    // 3. Bazani yaratish
                    let create_sql = format!("CREATE DATABASE \"{}\"", db_name);
                    if let Err(e) = sqlx::query(&create_sql).execute(&admin_pool).await {
                        tracing::error!("'{}' bazasini yaratib bo'lmadi: {}", db_name, e);
                    } else {
                        tracing::info!("✅ '{}' bazasi avtomatik yaratildi", db_name);
                    }
                } else {
                    tracing::debug!("'{}' bazasi mavjud", db_name);
                }

                admin_pool.close().await;
            }
            Err(e) => {
                tracing::warn!(
                    "Admin ulanish muvaffaqiyatsiz (baza mavjud deb davom etilmoqda): {}",
                    e
                );
            }
        }
    }

    // 4. Asosiy pool — maqsadli bazaga ulanish
    PgPoolOptions::new()
        .max_connections(20)
        .min_connections(5)
        .acquire_timeout(Duration::from_secs(10))
        .idle_timeout(Duration::from_secs(600))
        .connect(database_url)
        .await
        .map_err(AppError::DatabaseError)
}
