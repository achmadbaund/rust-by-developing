use serde::{Serialize, Deserialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Handbook {
    pub id: i32,
    pub lesson_id: i32,
    pub title: String,
    pub description: Option<String>,
    pub link: String, // External URL (Google Drive, PDF, etc.)
    pub gambar: Option<String>, // Cover image filename
    pub is_active: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HandbookWithDetails {
    pub id: i32,
    pub lesson_id: i32,
    pub lesson_name: String, // 'A-1', 'A-2', etc.
    pub title: String,
    pub description: Option<String>,
    pub link: String,
    pub gambar: Option<String>,
    pub is_active: Option<i32>,
}
