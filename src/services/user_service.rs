use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppError,
    models::{CreateUserDto, UserResponse},
    repositories::UserRepository,
    utils::hash_password,
};

pub struct UserService;

impl UserService {
    pub async fn create_user(pool: &PgPool, dto: CreateUserDto) -> Result<UserResponse, AppError> {
        let password_hash = hash_password(&dto.password)?;
        let user = UserRepository::create(
            pool,
            &dto.username,
            dto.email.as_deref(),
            &password_hash,
            &dto.full_name,
        )
        .await?;

        Ok(UserResponse {
            id: user.id,
            username: user.username,
            email: user.email,
            full_name: user.full_name,
            is_active: user.is_active,
        })
    }

    pub async fn get_user_by_id(pool: &PgPool, id: Uuid) -> Result<UserResponse, AppError> {
        let user = UserRepository::find_by_id(pool, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Foydalanuvchi topilmadi".to_string()))?;

        Ok(UserResponse {
            id: user.id,
            username: user.username,
            email: user.email,
            full_name: user.full_name,
            is_active: user.is_active,
        })
    }

    pub async fn list_users(pool: &PgPool) -> Result<Vec<UserResponse>, AppError> {
        let users = UserRepository::list_all(pool).await?;
        let res = users
            .into_iter()
            .map(|u| UserResponse {
                id: u.id,
                username: u.username,
                email: u.email,
                full_name: u.full_name,
                is_active: u.is_active,
            })
            .collect();
        Ok(res)
    }
}
