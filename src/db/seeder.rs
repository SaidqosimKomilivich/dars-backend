use sqlx::PgPool;
use tracing::info;

use crate::{
    config::AppConfig,
    errors::AppError,
    utils::{hash_password, verify_password},
};

/// `.env` faylidagi ma'lumotlar bo'yicha default admin foydalanuvchisini bazada yaratadi va parolini sinxronlaydi
pub async fn seed_default_admin(pool: &PgPool, config: &AppConfig) -> Result<(), AppError> {
    let username = &config.default_admin_username;
    let password = &config.default_admin_password;
    let email = &config.default_admin_email;
    let full_name = &config.default_admin_full_name;

    // 1. Admin foydalanuvchisi mavjudligini va uning joriy parolini tekshirish
    let existing_user: Option<(uuid::Uuid, String)> = sqlx::query_as(
        "SELECT id, password_hash FROM users WHERE username = $1"
    )
    .bind(username)
    .fetch_optional(pool)
    .await?;

    let user_id = match existing_user {
        Some((id, current_hash)) => {
            // Parolni tekshiramiz. Agar .env dagi parol bilan bazadagi hash mos kelmasa, parolni avtomatik yangilaymiz
            if !verify_password(password, &current_hash) {
                let new_hash = hash_password(password)?;
                sqlx::query(
                    "UPDATE users SET password_hash = $1, email = COALESCE($2, email), full_name = $3, updated_at = NOW() WHERE id = $4"
                )
                .bind(&new_hash)
                .bind(email)
                .bind(full_name)
                .bind(id)
                .execute(pool)
                .await?;
                info!("🔑 Default admin ('{}') paroli .env dagi ko'rsatilgan parolga muvaffaqiyatli sinxronlandi va yangilandi!", username);
            } else {
                info!("ℹ️ Default admin hisobi ('{}') bazada to'g'ri parol bilan mavjud", username);
            }
            id
        }
        None => {
            // 2. Yangi admin yaratish
            let password_hash = hash_password(password)?;

            let row: (uuid::Uuid,) = sqlx::query_as(
                "INSERT INTO users (username, email, password_hash, full_name, is_active)
                 VALUES ($1, $2, $3, $4, TRUE)
                 RETURNING id"
            )
            .bind(username)
            .bind(email)
            .bind(&password_hash)
            .bind(full_name)
            .fetch_one(pool)
            .await?;

            info!("🌱 Default admin hisobi muvaffaqiyatli yaratildi: username='{}'", username);
            row.0
        }
    };

    // 3. Role (SUPER_ADMIN / ADMIN) biriktirilganini ta'minlash
    let role_row: Option<(uuid::Uuid,)> = sqlx::query_as(
        "SELECT id FROM roles WHERE name = 'SUPER_ADMIN' OR name = 'ADMIN' ORDER BY is_system DESC LIMIT 1"
    )
    .fetch_optional(pool)
    .await?;

    if let Some((role_id,)) = role_row {
        sqlx::query(
            "INSERT INTO user_roles (user_id, role_id)
             VALUES ($1, $2)
             ON CONFLICT (user_id, role_id) DO NOTHING"
        )
        .bind(user_id)
        .bind(role_id)
        .execute(pool)
        .await?;
    }

    Ok(())
}
