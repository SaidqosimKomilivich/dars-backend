use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// -------------------------------------------------------------
// 1. USERS & AUTH MODELS
// -------------------------------------------------------------
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: Option<String>,
    pub password_hash: String,
    pub full_name: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub username: String,
    pub email: Option<String>,
    pub full_name: String,
    pub is_active: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserDto {
    pub username: String,
    pub email: Option<String>,
    pub password: String,
    pub full_name: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginDto {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserResponse,
}

// -------------------------------------------------------------
// 2. CATEGORY MODELS
// -------------------------------------------------------------
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
pub struct Category {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub display_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCategoryDto {
    pub parent_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub display_order: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCategoryDto {
    pub parent_id: Option<Uuid>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub display_order: Option<i32>,
}

// -------------------------------------------------------------
// 3. TOPIC MODELS
// -------------------------------------------------------------
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
pub struct Topic {
    pub id: Uuid,
    pub category_id: Option<Uuid>,
    pub author_id: Option<Uuid>,
    pub title: String,
    pub slug: String,
    pub summary: Option<String>,
    pub content_html: String,
    pub is_published: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub views_count: i32,
    pub display_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct TopicWithMedia {
    #[serde(flatten)]
    pub topic: Topic,
    pub category_name: Option<String>,
    pub media_files: Vec<MediaFile>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTopicDto {
    pub category_id: Option<Uuid>,
    pub title: String,
    pub summary: Option<String>,
    pub content_html: String,
    pub is_published: Option<bool>,
    pub display_order: Option<i32>,
    pub media_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTopicDto {
    pub title: Option<String>,
    pub summary: Option<String>,
    pub content_html: Option<String>,
    pub is_published: Option<bool>,
    pub display_order: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct TogglePublishDto {
    pub is_published: bool,
}

// -------------------------------------------------------------
// 4. MEDIA & UPLOAD MODELS
// -------------------------------------------------------------
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
pub struct MediaFile {
    pub id: Uuid,
    pub original_name: String,
    pub stored_name: String,
    pub storage_driver: String,
    pub storage_path: String,
    pub public_url: String,
    pub mime_type: String,
    pub file_size: i64,
    pub media_type: String,
    pub uploaded_by: Option<Uuid>,
    pub uploaded_at: DateTime<Utc>,
}

// -------------------------------------------------------------
// 5. AUDIT LOGS MODELS
// -------------------------------------------------------------
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
pub struct AuditLog {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub action: String,
    pub entity_name: String,
    pub entity_id: Option<Uuid>,
    pub old_values: Option<serde_json::Value>,
    pub new_values: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
}

// -------------------------------------------------------------
// GENERIC API RESPONSE
// -------------------------------------------------------------
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub message: String,
    pub data: Option<T>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T, message: &str) -> Self {
        Self {
            success: true,
            message: message.to_string(),
            data: Some(data),
        }
    }

    pub fn ok_msg(message: &str) -> ApiResponse<()> {
        ApiResponse {
            success: true,
            message: message.to_string(),
            data: None,
        }
    }
}
