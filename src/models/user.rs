use serde::{Serialize, Deserialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct User {
    pub id: i32,
    pub fullname: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: String,
    pub no_siswa: Option<String>,
    pub city: Option<String>,
    pub phone_num: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub role_id: i32,
    pub status: String,
    pub lesson_time: Option<i32>,
    pub gender: Option<String>,
    pub status_pembayaran: Option<String>,
    pub kekurangan: Option<i32>,
    pub image: Option<String>,
    pub last_login: Option<String>,
    /// Paket akses materi (1 = ya), selaras dengan OBS PHP `listening.php`
    pub paket_a1: i32,
    pub paket_a2: i32,
    pub paket_b1: i32,
    pub paket_b2: i32,
    pub paket_mini_sinif: i32,
}
