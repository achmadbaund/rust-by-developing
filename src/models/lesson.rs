use serde::{Serialize, Deserialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Lesson {
    pub id: i32,
    pub lesson: String, // 'A-1', 'A-2', 'B-1', 'B-2', 'Mini sınıf'
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SubLesson {
    pub id: i32,
    pub lesson_id: i32,
    pub title: String,
    pub description: Option<String>,
}
