use actix_files as fs;
use actix_web::{middleware as actix_middleware, web, App, HttpServer};
use std::time::Duration as StdDuration;
use tracing::info;
use tracing_appender::rolling;
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer};


mod auth;
mod config;
mod db;
mod errors;
mod extractors;
mod handlers;
mod media;
mod middleware;
mod models;
mod repositories;
mod security;
mod services;
mod utils;

use config::AppConfig;
use db::create_db_pool;
use handlers::*;
use security::SecurityHeaders;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();

    // ── Log papkasini yaratish ────────────────────────────────────────────
    let log_dir = std::env::var("LOG_DIR").unwrap_or_else(|_| "logs".to_string());
    std::fs::create_dir_all(&log_dir).expect("Log papkasini yaratib bo'lmadi");

    // ── Kunlik fayl yozuvchi (har kuni yangi fayl: logs/darslik.2026-07-30) ──
    let file_appender = rolling::daily(&log_dir, "darslik");
    let (non_blocking, _file_guard) = tracing_appender::non_blocking(file_appender);

    let env_filter = EnvFilter::from_default_env()
        .add_directive("info".parse().unwrap());

    // ── Layer 1: Terminal (o'qishli format) ──────────────────────────────
    let console_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(false)
        .with_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()));

    // ── Layer 2: Fayl (JSON format, kunlik) ─────────────────────────────
    let file_layer = fmt::layer()
        .json()
        .with_writer(non_blocking)
        .with_target(true)
        .with_thread_ids(true)
        .with_filter(env_filter);

    tracing_subscriber::registry()
        .with(console_layer)
        .with(file_layer)
        .init();

    let config = AppConfig::from_env();
    info!(
        "🚀 Server {}:{} da ishga tushmoqda [{}]",
        config.host,
        config.port,
        if config.is_production { "PRODUCTION 🔒" } else { "DEVELOPMENT 🔧" }
    );

    tokio::fs::create_dir_all(&config.upload_dir).await?;

    let pool = create_db_pool(&config.database_url)
        .await
        .expect("PostgreSQL ulanishda xatolik");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Migratsiyalarni bajarishda xatolik");

    // ── Default Admin Seeder (.env ma'lumotlari asosida) ─────────────────
    db::seed_default_admin(&pool, &config)
        .await
        .expect("Default admin seeder bajarishda xatolik");

    // ── Background Cleanup Tasks ─────────────────────────────────────────
    let cleanup_pool = pool.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(StdDuration::from_secs(3600));
        loop {
            interval.tick().await;
            // JWT blacklist tozalash
            auth::TokenBlacklist::cleanup_expired();
            // Brute force eskirgan yozuvlarni tozalash
            security::BruteForceGuard::cleanup();
            // Rate limiter tozalash (1 daqiqalik window)
            security::RateLimiter::cleanup(60);
            // DB dagi eskirgan refresh tokenlarni tozalash
            if let Ok(n) = auth::SessionManager::cleanup_expired_tokens(&cleanup_pool).await {
                if n > 0 {
                    info!("🧹 {} ta eskirgan session o'chirildi", n);
                }
            }
        }
    });

    let bind_address = format!("{}:{}", config.host, config.port);
    let app_config = web::Data::new(config.clone());
    let db_pool = web::Data::new(pool);
    let frontend_url = config.frontend_url.clone();
    let upload_dir = config.upload_dir.clone();
    let is_production = config.is_production;

    HttpServer::new(move || {
        App::new()
            .app_data(app_config.clone())
            .app_data(db_pool.clone())
            // ── Layer 1 & 2: Global Security Middleware ──────────────────
            .wrap(SecurityHeaders::new(is_production))   // CSP, HSTS, X-Frame-Options...
            .wrap(actix_middleware::Logger::default())    // Request logging
            .wrap(middleware::configure_cors(&frontend_url)) // CORS
            // ── Static Files ─────────────────────────────────────────────
            .service(
                fs::Files::new("/uploads", &upload_dir)
                    .show_files_listing()
                    .use_etag(true)        // Cache control
                    .use_last_modified(true),
            )
            // ── API V1 ───────────────────────────────────────────────────
            .service(
                web::scope("/api/v1")
                    // Public Endpoints (no auth required)
                    .service(
                        web::scope("/public")
                            .route("/categories", web::get().to(list_public_categories))
                            .route("/topics", web::get().to(list_public_topics))
                            .route("/topics/{slug}", web::get().to(get_public_topic_by_slug))
                            .route("/settings", web::get().to(get_public_settings)),
                    )
                    // Public Media Streaming (HTTP Range)
                    .route("/media/stream/{id}", web::get().to(stream_video))
                    // Auth Endpoints
                    .service(
                        web::scope("/auth")
                            .route("/login",   web::post().to(login))
                            .route("/logout",  web::post().to(logout))
                            .route("/refresh", web::post().to(refresh))
                            .route("/me",      web::get().to(me)),
                    )
                    // Admin Protected Endpoints (JWT required)
                    .service(
                        web::scope("/admin")
                            .route("/update-credentials", web::post().to(update_credentials))
                            .route("/categories",         web::post().to(create_category))
                            .route("/categories/{id}",    web::put().to(update_category))
                            .route("/categories/{id}",    web::delete().to(delete_category))
                            .route("/topics",             web::get().to(list_admin_topics))
                            .route("/topics",             web::post().to(create_topic))
                            .route("/topics/{id}",        web::put().to(update_topic))
                            .route("/topics/{id}/publish",web::patch().to(toggle_topic_publish))
                            .route("/topics/{id}",        web::delete().to(delete_topic))
                            .route("/media",              web::get().to(list_media))
                            .route("/media/{id}",         web::delete().to(delete_media))
                            .route("/upload",             web::post().to(upload_files))
                            .route("/settings",           web::get().to(get_admin_settings))
                            .route("/settings",           web::post().to(update_settings)),
                    ),
            )
    })
    .bind(&bind_address)?
    .run()
    .await
}
