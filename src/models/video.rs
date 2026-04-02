use serde::{Serialize, Deserialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Video {
    pub id: i32,
    pub lesson_id: i32,
    pub topik: String, // 'Ders' or 'Ek Videolar'
    pub title: String,
    pub description: Option<String>,
    pub link: String, // YouTube URL
    pub is_active: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct VideoWithDetails {
    pub id: i32,
    pub lesson_id: i32,
    pub lesson_name: String, // 'A-1', 'A-2', etc.
    pub topik: String,
    pub title: String,
    pub description: Option<String>,
    pub link: String,
    pub is_active: Option<i32>,
}
