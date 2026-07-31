use actix_web::{web, HttpResponse};
use serde::Deserialize;
use sqlx::PgPool;

use crate::{
    errors::AppError,
    extractors::jwt::AuthenticatedAdmin,
    models::ApiResponse,
    repositories::UserRepository,
};

#[derive(Deserialize)]
pub struct UpdateCredentialsDto {
    pub current_password: String,
    pub new_username: Option<String>,
    pub new_password: Option<String>,
}

pub async fn update_credentials(
    pool: web::Data<PgPool>,
    admin: AuthenticatedAdmin,
    dto: web::Json<UpdateCredentialsDto>,
) -> Result<HttpResponse, AppError> {
    let user = UserRepository::find_by_id(&pool, admin.user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Foydalanuvchi topilmadi".to_string()))?;

    // 1. Joriy parolni tekshirish
    if !crate::utils::verify_password(&dto.current_password, &user.password_hash) {
        return Err(AppError::Unauthorized("Joriy parol noto'g'ri".to_string()));
    }

    let mut updated_username = user.username.clone();
    let mut updated_hash = user.password_hash.clone();

    // 2. Yangi username berilgan bo'lsa
    if let Some(ref new_uname) = dto.new_username {
        let trimmed = new_uname.trim();
        if !trimmed.is_empty() && trimmed != user.username {
            // Username band emasligini tekshirish
            let exists = UserRepository::find_by_username(&pool, trimmed).await?;
            if exists.is_some() {
                return Err(AppError::BadRequest("Ushbu foydalanuvchi nomi band".to_string()));
            }
            updated_username = trimmed.to_string();
        }
    }

    // 3. Yangi parol berilgan bo'lsa
    if let Some(ref new_pass) = dto.new_password {
        let trimmed_pass = new_pass.trim();
        if !trimmed_pass.is_empty() {
            if trimmed_pass.len() < 6 {
                return Err(AppError::BadRequest("Yangi parol kamida 6 ta belgidan iborat bo'lishi kerak".to_string()));
            }
            updated_hash = crate::utils::hash_password(trimmed_pass)?;
        }
    }

    // 4. Bazada yangilash
    sqlx::query(
        "UPDATE users SET username = $1, password_hash = $2, updated_at = NOW() WHERE id = $3"
    )
    .bind(&updated_username)
    .bind(&updated_hash)
    .bind(admin.user_id)
    .execute(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse::success(
        serde_json::json!({
            "username": updated_username
        }),
        "Kirish ma'lumotlari muvaffaqiyatli yangilandi"
    )))
}
