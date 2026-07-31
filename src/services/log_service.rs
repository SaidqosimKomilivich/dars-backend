use sqlx::PgPool;
use uuid::Uuid;

use crate::{errors::AppError, models::AuditLog, repositories::LogRepository};

pub struct LogService;

impl LogService {
    #[allow(dead_code)]
    pub async fn log_action(
        pool: &PgPool,
        user_id: Option<Uuid>,
        action: &str,
        entity_name: &str,
        entity_id: Option<Uuid>,
        old_values: Option<serde_json::Value>,
        new_values: Option<serde_json::Value>,
        ip_address: Option<&str>,
        user_agent: Option<&str>,
    ) -> Result<AuditLog, AppError> {
        LogRepository::create_audit_log(
            pool,
            user_id,
            action,
            entity_name,
            entity_id,
            old_values,
            new_values,
            ip_address,
            user_agent,
        )
        .await
    }

    pub async fn get_audit_logs(pool: &PgPool) -> Result<Vec<AuditLog>, AppError> {
        LogRepository::list_audit_logs(pool).await
    }
}
