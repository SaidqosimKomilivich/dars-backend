use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    #[allow(dead_code)]
    pub jwt_expiration: i64,
    pub upload_dir: String,
    pub frontend_url: String,
    pub is_production: bool,
    pub default_admin_username: String,
    pub default_admin_password: String,
    pub default_admin_email: String,
    pub default_admin_full_name: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        let is_production = env::var("ENVIRONMENT")
            .unwrap_or_default()
            .to_lowercase() == "production";

        Self {
            host: env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .expect("PORT must be a valid number"),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/darslik_db".to_string()),
            jwt_secret: env::var("JWT_SECRET")
                .expect("JWT_SECRET must be set in environment (minimum 32 chars)"),
            jwt_expiration: env::var("JWT_EXPIRATION")
                .unwrap_or_else(|_| "900".to_string())
                .parse()
                .unwrap_or(900),
            upload_dir: env::var("UPLOAD_DIR").unwrap_or_else(|_| "../../uploads".to_string()),
            frontend_url: env::var("FRONTEND_URL")
                .unwrap_or_else(|_| "http://localhost:5173".to_string()),
            is_production,
            default_admin_username: env::var("DEFAULT_ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string()),
            default_admin_password: env::var("DEFAULT_ADMIN_PASSWORD").unwrap_or_else(|_| "password123".to_string()),
            default_admin_email: env::var("DEFAULT_ADMIN_EMAIL").unwrap_or_else(|_| "admin@darslik.uz".to_string()),
            default_admin_full_name: env::var("DEFAULT_ADMIN_FULL_NAME").unwrap_or_else(|_| "Bosh Administrator".to_string()),
        }
    }
}
