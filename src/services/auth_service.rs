use crate::models::{LoginRequest, LoginResponse, UserResponse, Role};
use crate::repositories::UserRepository;
use bcrypt::verify;
use jsonwebtoken::{encode, EncodingKey, Header};
use chrono::{Duration, Utc};
use anyhow::Result;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub user_id: i32,
    pub role_id: i32,
    pub exp: i64,
}

pub struct AuthService {
    repository: UserRepository,
    jwt_secret: String,
}

impl AuthService {
    pub fn new(repository: UserRepository, jwt_secret: String) -> Self {
        Self { repository, jwt_secret }
    }

    pub async fn login(&self, req: LoginRequest) -> Result<LoginResponse> {
        let user = self.repository.find_by_email(&req.fullname).await?
            .ok_or_else(|| anyhow::anyhow!("Invalid credentials"))?;

        // Hash dari PHP sering memakai prefix `$2y$` (bcrypt). Rust `bcrypt` umumnya menerima `$2b$`.
        // Kita normalisasi supaya user hasil migrasi bisa login tanpa reset password.
        let stored_hash = if user.password.starts_with("$2y$") {
            user.password.replacen("$2y$", "$2b$", 1)
        } else {
            user.password.clone()
        };

        let is_valid = verify(&req.password, &stored_hash)
            .map_err(|_| anyhow::anyhow!("Password verification failed"))?;

        if !is_valid {
            return Err(anyhow::anyhow!("Invalid credentials"));
        }

        // Update last login
        self.repository.update_last_login(user.id).await?;

        // Generate JWT token
        let expiration = Utc::now()
            .checked_add_signed(Duration::hours(24))
            .expect("valid timestamp")
            .timestamp();

        let claims = Claims {
            sub: user.fullname.clone(),
            user_id: user.id,
            role_id: user.role_id,
            exp: expiration,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_ref()),
        )?;

        // Build user response
        let role = self.get_role_name(user.role_id);
        let user_response = UserResponse {
            id: user.id,
            fullname: user.fullname,
            email: user.email,
            no_siswa: user.no_siswa,
            city: user.city,
            phone_num: user.phone_num,
            start_date: user.start_date,
            end_date: user.end_date,
            role_id: user.role_id,
            role,
            status: user.status,
            lesson_time: user.lesson_time,
            gender: user.gender,
            status_pembayaran: user.status_pembayaran,
            kekurangan: user.kekurangan,
            image: user.image,
            last_login: user.last_login,
        };

        Ok(LoginResponse {
            token,
            user: user_response,
        })
    }

    fn get_role_name(&self, role_id: i32) -> String {
        match role_id {
            1 => "Admin".to_string(),
            2 => "A-1".to_string(),
            3 => "A-2".to_string(),
            4 => "B-1".to_string(),
            5 => "B-2".to_string(),
            6 => "DENEME".to_string(),
            _ => "Unknown".to_string(),
        }
    }
}
