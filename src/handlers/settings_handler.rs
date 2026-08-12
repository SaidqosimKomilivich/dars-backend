use actix_web::{web, HttpResponse};
use serde::Deserialize;
use sqlx::{PgPool, Row};

use crate::{
    errors::AppError,
    extractors::jwt::AuthenticatedAdmin,
    models::ApiResponse,
};

#[derive(Deserialize)]
pub struct UpdateSettingsDto {
    pub site_name: Option<String>,
    pub maintenance_mode: Option<bool>,
    pub about_page: Option<serde_json::Value>,
    pub contact_page: Option<serde_json::Value>,
    pub social_links: Option<serde_json::Value>,
    pub home_hero: Option<serde_json::Value>,
    pub home_videos: Option<serde_json::Value>,
    pub home_quizzes: Option<serde_json::Value>,
    pub home_quotes: Option<serde_json::Value>,
    pub home_latest_timeline: Option<serde_json::Value>,
    pub home_roadmap: Option<serde_json::Value>,
    pub home_stats: Option<serde_json::Value>,
}

/// GET /api/v1/public/settings
pub async fn get_public_settings(pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    let rows = sqlx::query(
        "SELECT key, value FROM settings WHERE is_public = TRUE OR key IN ('site_name', 'maintenance_mode')"
    )
    .fetch_all(pool.get_ref())
    .await?;

    let mut map = serde_json::Map::new();
    for row in rows {
        let key: String = row.get("key");
        let val: serde_json::Value = row.get("value");
        map.insert(key, val);
    }

    Ok(HttpResponse::Ok().json(ApiResponse::success(map, "Public sozlamalar")))
}

/// GET /api/v1/admin/settings
pub async fn get_admin_settings(
    pool: web::Data<PgPool>,
    _admin: AuthenticatedAdmin,
) -> Result<HttpResponse, AppError> {
    let rows = sqlx::query(
        "SELECT key, value FROM settings"
    )
    .fetch_all(pool.get_ref())
    .await?;

    let mut map = serde_json::Map::new();
    for row in rows {
        let key: String = row.get("key");
        let val: serde_json::Value = row.get("value");
        map.insert(key, val);
    }

    Ok(HttpResponse::Ok().json(ApiResponse::success(map, "Barcha sozlamalar")))
}

/// POST /api/v1/admin/settings
pub async fn update_settings(
    pool: web::Data<PgPool>,
    _admin: AuthenticatedAdmin,
    dto: web::Json<UpdateSettingsDto>,
) -> Result<HttpResponse, AppError> {
    if let Some(ref site_name) = dto.site_name {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('site_name', $1, 'Platformaning rasmiy nomi', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(serde_json::json!(site_name))
        .execute(pool.get_ref())
        .await?;
    }

    if let Some(maintenance_mode) = dto.maintenance_mode {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('maintenance_mode', $1, 'Profilaktika rejimi holati', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(serde_json::json!(maintenance_mode))
        .execute(pool.get_ref())
        .await?;
    }

    if let Some(ref about_page) = dto.about_page {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('about_page', $1, 'Biz haqimizda sahifasi kontenti', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(about_page)
        .execute(pool.get_ref())
        .await?;
    }

    if let Some(ref contact_page) = dto.contact_page {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('contact_page', $1, 'Aloqa ma''lumotlari', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(contact_page)
        .execute(pool.get_ref())
        .await?;
    }

    if let Some(ref social_links) = dto.social_links {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('social_links', $1, 'Ijtimoiy tarmoqlar havolalari', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(social_links)
        .execute(pool.get_ref())
        .await?;
    }

    if let Some(ref home_hero) = dto.home_hero {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('home_hero', $1, 'Bosh sahifa Hero banner sozlamalari', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(home_hero)
        .execute(pool.get_ref())
        .await?;
    }

    if let Some(ref home_videos) = dto.home_videos {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('home_videos', $1, 'Bosh sahifa video darslari ro''yxati', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(home_videos)
        .execute(pool.get_ref())
        .await?;
    }

    if let Some(ref home_quizzes) = dto.home_quizzes {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('home_quizzes', $1, 'Bosh sahifa testlari ro''yxati', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(home_quizzes)
        .execute(pool.get_ref())
        .await?;
    }

    if let Some(ref home_quotes) = dto.home_quotes {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('home_quotes', $1, 'Bosh sahifa psixologik iqtiboslari', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(home_quotes)
        .execute(pool.get_ref())
        .await?;
    }

    if let Some(ref home_latest_timeline) = dto.home_latest_timeline {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('home_latest_timeline', $1, 'Bosh sahifa eng so''nggi materiallari', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(home_latest_timeline)
        .execute(pool.get_ref())
        .await?;
    }

    if let Some(ref home_roadmap) = dto.home_roadmap {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('home_roadmap', $1, 'Bosh sahifa roadmap bosqichlari', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(home_roadmap)
        .execute(pool.get_ref())
        .await?;
    }

    if let Some(ref home_stats) = dto.home_stats {
        sqlx::query(
            "INSERT INTO settings (key, value, description, is_public)
             VALUES ('home_stats', $1, 'Bosh sahifa statistikalar resurslari', TRUE)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"
        )
        .bind(home_stats)
        .execute(pool.get_ref())
        .await?;
    }

    Ok(HttpResponse::Ok().json(ApiResponse::success((), "Sozlamalar yangilandi")))
}
