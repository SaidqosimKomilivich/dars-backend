/// Security Layer 3: Audit Logger
///
/// Qatlam: Service Layer — muhim amallar amalga oshganda ishlaydi
/// Maqsad:
///   - Kim nima qildi, qachon, qayerdan — barcha admin amallari log qilinadi
///   - Forensics: hodisa sodir bo'lganda tekshirish imkonini beradi
///   - Compliance: GDPR va boshqa qoidalarga mos kelish

use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;

pub struct AuditLogger;

#[derive(Debug)]
#[allow(dead_code)]
pub enum AuditAction {
    Login,
    Logout,
    LoginFailed,
    TokenRefresh,
    // Topics
    TopicCreated,
    TopicUpdated,
    TopicDeleted,
    // Categories
    CategoryCreated,
    CategoryDeleted,
    // Media
    FileUploaded,
    FileDeleted,
    // Users
    UserCreated,
    UserDeactivated,
}

impl AuditAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            AuditAction::Login            => "LOGIN",
            AuditAction::Logout           => "LOGOUT",
            AuditAction::LoginFailed      => "LOGIN_FAILED",
            AuditAction::TokenRefresh     => "TOKEN_REFRESH",
            AuditAction::TopicCreated     => "TOPIC_CREATED",
            AuditAction::TopicUpdated     => "TOPIC_UPDATED",
            AuditAction::TopicDeleted     => "TOPIC_DELETED",
            AuditAction::CategoryCreated  => "CATEGORY_CREATED",
            AuditAction::CategoryDeleted  => "CATEGORY_DELETED",
            AuditAction::FileUploaded     => "FILE_UPLOADED",
            AuditAction::FileDeleted      => "FILE_DELETED",
            AuditAction::UserCreated      => "USER_CREATED",
            AuditAction::UserDeactivated  => "USER_DEACTIVATED",
        }
    }
}

impl AuditLogger {
    /// Async audit log yozish — fire and forget (tokio::spawn bilan)
    pub fn log_async(
        pool: PgPool,
        user_id: Option<Uuid>,
        action: AuditAction,
        entity_name: &'static str,
        entity_id: Option<Uuid>,
        ip_address: Option<String>,
        user_agent: Option<String>,
        new_values: Option<serde_json::Value>,
    ) {
        let action_str = action.as_str().to_string();
        tokio::spawn(async move {
            let result = sqlx::query(
                "INSERT INTO audit_logs (user_id, action, entity_name, entity_id, new_values, ip_address, user_agent)
                 VALUES ($1, $2, $3, $4, $5, $6::inet, $7)"
            )
            .bind(user_id)
            .bind(&action_str)
            .bind(entity_name)
            .bind(entity_id)
            .bind(new_values)
            .bind(ip_address.as_deref())
            .bind(user_agent.as_deref())
            .execute(&pool)
            .await;

            if let Err(e) = result {
                tracing::error!("Audit log yozishda xatolik: {}", e);
            }
        });
    }

    /// Sinxron log (muhim operatsiyalar uchun)
    #[allow(dead_code)]
    pub async fn log(
        pool: &PgPool,
        user_id: Option<Uuid>,
        action: AuditAction,
        entity_name: &str,
        entity_id: Option<Uuid>,
        ip_address: Option<&str>,
        new_values: Option<serde_json::Value>,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO audit_logs (user_id, action, entity_name, entity_id, new_values, ip_address)
             VALUES ($1, $2, $3, $4, $5, $6::inet)"
        )
        .bind(user_id)
        .bind(action.as_str())
        .bind(entity_name)
        .bind(entity_id)
        .bind(new_values)
        .bind(ip_address)
        .execute(pool)
        .await?;
        Ok(())
    }
}
