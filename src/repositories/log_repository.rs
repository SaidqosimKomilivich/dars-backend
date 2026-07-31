use sqlx::PgPool;
use uuid::Uuid;

use crate::{errors::AppError, models::AuditLog};

pub struct LogRepository;

impl LogRepository {
    #[allow(dead_code)]
    pub async fn create_audit_log(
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
        let log = sqlx::query_as::<_, AuditLog>(
            "INSERT INTO audit_logs (user_id, action, entity_name, entity_id, old_values, new_values, ip_address, user_agent)
             VALUES ($1, $2, $3, $4, $5, $6, $7::inet, $8)
             RETURNING *",
        )
        .bind(user_id)
        .bind(action)
        .bind(entity_name)
        .bind(entity_id)
        .bind(old_values)
        .bind(new_values)
        .bind(ip_address)
        .bind(user_agent)
        .fetch_one(pool)
        .await?;

        Ok(log)
    }

    pub async fn list_audit_logs(pool: &PgPool) -> Result<Vec<AuditLog>, AppError> {
        let logs = sqlx::query_as::<_, AuditLog>("SELECT * FROM audit_logs ORDER BY created_at DESC LIMIT 100")
            .fetch_all(pool)
            .await?;
        Ok(logs)
    }
}
