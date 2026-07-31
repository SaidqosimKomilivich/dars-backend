use sqlx::PgPool;
use uuid::Uuid;

use crate::{errors::AppError, models::Category};

pub struct CategoryRepository;

impl CategoryRepository {
    pub async fn list_all(pool: &PgPool) -> Result<Vec<Category>, AppError> {
        let categories = sqlx::query_as::<_, Category>(
            "SELECT * FROM categories ORDER BY display_order ASC, title ASC",
        )
        .fetch_all(pool)
        .await?;
        Ok(categories)
    }

    pub async fn create(
        pool: &PgPool,
        parent_id: Option<Uuid>,
        title: &str,
        slug: &str,
        description: Option<&str>,
        icon: Option<&str>,
        display_order: i32,
    ) -> Result<Category, AppError> {
        let category = sqlx::query_as::<_, Category>(
            "INSERT INTO categories (parent_id, title, slug, description, icon, display_order)
             VALUES ($1, $2, $3, $4, $5, $6)
             RETURNING *",
        )
        .bind(parent_id)
        .bind(title)
        .bind(slug)
        .bind(description)
        .bind(icon)
        .bind(display_order)
        .fetch_one(pool)
        .await?;

        Ok(category)
    }

    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Category>, AppError> {
        let category = sqlx::query_as::<_, Category>("SELECT * FROM categories WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        Ok(category)
    }

    pub async fn update(
        pool: &PgPool,
        id: Uuid,
        title: &str,
        slug: &str,
        description: Option<&str>,
        icon: Option<&str>,
    ) -> Result<Category, AppError> {
        let category = sqlx::query_as::<_, Category>(
            "UPDATE categories
             SET title = $1, slug = $2, description = $3, icon = $4, updated_at = NOW()
             WHERE id = $5
             RETURNING *",
        )
        .bind(title)
        .bind(slug)
        .bind(description)
        .bind(icon)
        .bind(id)
        .fetch_one(pool)
        .await?;

        Ok(category)
    }

    pub async fn delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
        let rows = sqlx::query("DELETE FROM categories WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?
            .rows_affected();
        Ok(rows > 0)
    }
}
