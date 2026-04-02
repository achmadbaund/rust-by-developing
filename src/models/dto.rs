use utoipa::ToSchema;
use validator::Validate;
use serde::{Serialize, Deserialize};

// ============================================================
// AUTH DTOs
// ============================================================

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub fullname: String,
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserResponse,
}

// ============================================================
// USER DTOs
// ============================================================

#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct CreateUserRequest {
    #[validate(length(min = 1, max = 255))]
    pub fullname: String,

    #[validate(email)]
    pub email: String,

    #[validate(length(min = 8))]
    pub password1: String,
    pub password2: String,

    #[validate(length(min = 1, max = 50))]
    pub city: Option<String>,

    #[validate(length(max = 20))]
    pub phone_num: Option<String>,

    pub start_date: Option<String>,
    pub role_id: i32,
    pub status: String,
    pub lesson_time: Option<i32>,

    #[validate(length(max = 20))]
    pub gender: Option<String>,

    pub status_pembayaran: Option<String>,
    pub kekurangan: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct UpdateUserRequest {
    #[validate(length(min = 1, max = 255))]
    pub fullname: String,

    #[validate(email)]
    pub email: String,

    #[validate(length(min = 1, max = 50))]
    pub city: Option<String>,

    #[validate(length(max = 20))]
    pub phone_num: Option<String>,

    pub end_date: Option<String>,
    pub role_id: i32,
    pub status: String,
    pub lesson_time: Option<i32>,

    #[validate(length(max = 20))]
    pub gender: Option<String>,

    pub status_pembayaran: Option<String>,
    pub kekurangan: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ListUsersQuery {
    pub role_id: Option<i32>,
    pub keyword: Option<String>,
    pub page: Option<u32>,
    pub size: Option<u32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserResponse {
    pub id: i32,
    pub fullname: String,
    pub email: String,
    pub no_siswa: Option<String>,
    pub city: Option<String>,
    pub phone_num: Option<String>,
    pub start_date: Option<String>,  // Changed to String
    pub end_date: Option<String>,    // Changed to String
    pub role_id: i32,
    pub role: String,
    pub status: String,
    pub lesson_time: Option<i32>,
    pub gender: Option<String>,
    pub status_pembayaran: Option<String>,
    pub kekurangan: Option<i32>,
    pub image: Option<String>,
    pub last_login: Option<String>,
}

// ============================================================
// AUDIO DTOs
// ============================================================

#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct CreateAudioRequest {
    #[validate(length(min = 1, max = 255))]
    pub judul: String,

    #[validate(length(max = 255))]
    pub sub_judul: Option<String>,

    pub dialog: Option<String>,
    pub kelimeler: Option<String>,
    pub user_sub_lesson_id: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct UpdateAudioRequest {
    #[validate(length(min = 1, max = 255))]
    pub judul: String,

    #[validate(length(max = 255))]
    pub sub_judul: Option<String>,

    pub dialog: Option<String>,
    pub kelimeler: Option<String>,
    pub user_sub_lesson_id: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ListAudioQuery {
    pub user_sub_lesson_id: Option<i32>,
    pub keyword: Option<String>,
    pub page: Option<u32>,
    pub size: Option<u32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AudioResponse {
    pub id: i32,
    pub user_sub_lesson_id: Option<i32>,
    pub sub_lesson_title: Option<String>,
    pub judul: String,
    pub sub_judul: Option<String>,
    pub dialog: Option<String>,
    pub kelimeler: Option<String>,
    pub audio_url: String,
    pub created: Option<String>,
    pub updated: Option<String>,
}

// ============================================================
// User Dinleme (mirror OBS listening.php / listening_details.php)
// ============================================================

#[derive(Debug, Serialize, ToSchema)]
pub struct DinlemeSubLessonItem {
    pub id: i32,
    pub title: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DinlemeLessonSection {
    pub id: i32,
    pub lesson: String,
    pub sub_lessons: Vec<DinlemeSubLessonItem>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DinlemeIndexResponse {
    pub lessons: Vec<DinlemeLessonSection>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DinlemeSubLessonDetailResponse {
    pub sub_lesson_id: i32,
    pub sub_lesson_title: String,
    pub audios: Vec<AudioResponse>,
}

// ============================================================
// VIDEO DTOs
// ============================================================

#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct CreateVideoRequest {
    pub lesson_id: i32,

    #[validate(length(min = 1, max = 50))]
    pub topik: String, // 'Ders' or 'Ek Videolar'

    #[validate(length(min = 1, max = 255))]
    pub title: String,

    pub description: Option<String>,

    #[validate(length(min = 1, max = 500))]
    pub link: String,
}

#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct UpdateVideoRequest {
    pub lesson_id: i32,

    #[validate(length(min = 1, max = 50))]
    pub topik: String,

    #[validate(length(min = 1, max = 255))]
    pub title: String,

    pub description: Option<String>,

    #[validate(length(min = 1, max = 500))]
    pub link: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ListVideoQuery {
    pub lesson_id: Option<i32>,
    pub topik: Option<String>,
    pub keyword: Option<String>,
    pub page: Option<u32>,
    pub size: Option<u32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VideoResponse {
    pub id: i32,
    pub lesson_id: i32,
    pub lesson_name: String,
    pub topik: String,
    pub title: String,
    pub description: Option<String>,
    pub link: String,
    pub is_active: Option<i32>,
}

// ============================================================
// HANDBOOK DTOs
// ============================================================

#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct CreateHandbookRequest {
    pub lesson_id: i32,

    #[validate(length(min = 1, max = 255))]
    pub title: String,

    pub description: Option<String>,

    #[validate(length(min = 1, max = 500))]
    pub link: String,
}

#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct UpdateHandbookRequest {
    pub lesson_id: i32,

    #[validate(length(min = 1, max = 255))]
    pub title: String,

    pub description: Option<String>,

    #[validate(length(min = 1, max = 500))]
    pub link: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ListHandbookQuery {
    pub lesson_id: Option<i32>,
    pub keyword: Option<String>,
    pub page: Option<u32>,
    pub size: Option<u32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HandbookResponse {
    pub id: i32,
    pub lesson_id: i32,
    pub lesson_name: String,
    pub title: String,
    pub description: Option<String>,
    pub link: String,
    pub image_url: Option<String>,
    pub is_active: Option<i32>,
}

// ============================================================
// LESSON/SUB-LESSON DTOs
// ============================================================

#[derive(Debug, Serialize, ToSchema)]
pub struct LessonResponse {
    pub id: i32,
    pub lesson: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SubLessonResponse {
    pub id: i32,
    pub lesson_id: i32,
    pub title: String,
    pub description: Option<String>,
}

// ============================================================
// PAGINATION DTOs
// ============================================================

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: PaginationMeta,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginationMeta {
    pub page: u32,
    pub size: u32,
    pub total: u32,
    pub total_pages: u32,
}
