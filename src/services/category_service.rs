use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppError,
    models::{Category, CreateCategoryDto, UpdateCategoryDto},
    repositories::CategoryRepository,
    utils::slugify,
};

pub struct CategoryService;

impl CategoryService {
    pub async fn get_all_categories(pool: &PgPool) -> Result<Vec<Category>, AppError> {
        CategoryRepository::list_all(pool).await
    }

    pub async fn create_category(pool: &PgPool, dto: CreateCategoryDto) -> Result<Category, AppError> {
        let slug = slugify(&dto.title);
        CategoryRepository::create(
            pool,
            dto.parent_id,
            &dto.title,
            &slug,
            dto.description.as_deref(),
            dto.icon.as_deref(),
            dto.display_order.unwrap_or(0),
        )
        .await
    }

    pub async fn update_category(
        pool: &PgPool,
        id: Uuid,
        dto: UpdateCategoryDto,
    ) -> Result<Category, AppError> {
        let existing = CategoryRepository::find_by_id(pool, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Fan topilmadi".to_string()))?;

        let title = dto.title.unwrap_or(existing.title);
        let slug = slugify(&title);
        let description = dto.description.or(existing.description);
        let icon = dto.icon.or(existing.icon);

        CategoryRepository::update(
            pool,
            id,
            &title,
            &slug,
            description.as_deref(),
            icon.as_deref(),
        )
        .await
    }

    pub async fn delete_category(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
        let deleted = CategoryRepository::delete(pool, id).await?;
        if !deleted {
            return Err(AppError::NotFound("Kategoriya topilmadi".to_string()));
        }
        Ok(())
    }
}
