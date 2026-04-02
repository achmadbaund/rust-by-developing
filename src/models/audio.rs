use serde::{Serialize, Deserialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Audio {
    pub id: i32,
    pub user_sub_lesson_id: Option<i32>,
    pub judul: String,
    pub sub_judul: Option<String>,
    pub dialog: Option<String>,
    pub kelimeler: Option<String>,
    pub audio: String, // File path
    pub created: Option<String>,
    pub updated: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AudioWithDetails {
    pub id: i32,
    pub user_sub_lesson_id: Option<i32>,
    pub sub_lesson_title: Option<String>,
    pub judul: String,
    pub sub_judul: Option<String>,
    pub dialog: Option<String>,
    pub kelimeler: Option<String>,
    pub audio: String,
    pub created: Option<String>,
    pub updated: Option<String>,
}
