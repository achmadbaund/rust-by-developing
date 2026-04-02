use crate::models::{User, CreateUserRequest, UpdateUserRequest, UserResponse, ListUsersQuery, PaginatedResponse, PaginationMeta};
use crate::repositories::UserRepository;
use anyhow::Result;
use bcrypt::{hash, DEFAULT_COST};

pub struct UserService {
    repository: UserRepository,
}

impl UserService {
    pub fn new(repository: UserRepository) -> Self {
        Self { repository }
    }

    pub async fn create_user(&self, req: CreateUserRequest) -> Result<UserResponse> {
        // Validate passwords match
        if req.password1 != req.password2 {
            return Err(anyhow::anyhow!("Passwords do not match"));
        }

        // Hash password
        let password_hash = hash(&req.password1, DEFAULT_COST)?;

        // Generate student number
        let no_siswa = self.repository.generate_student_number().await?;

        // Keep dates as strings for now
        let start_date = req.start_date;
        let end_date = start_date.clone(); // Will be calculated differently

        let user = User {
            id: 0,
            fullname: req.fullname.clone(),
            email: req.email,
            password: password_hash,
            no_siswa: Some(no_siswa.clone()),
            city: req.city,
            phone_num: req.phone_num,
            start_date,
            end_date,
            role_id: req.role_id,
            status: req.status,
            lesson_time: req.lesson_time,
            gender: req.gender,
            status_pembayaran: req.status_pembayaran,
            kekurangan: req.kekurangan,
            image: None,
            last_login: None,
            paket_a1: 0,
            paket_a2: 0,
            paket_b1: 0,
            paket_b2: 0,
            paket_mini_sinif: 0,
        };

        let created = self.repository.create(&user).await?;
        Ok(self.to_response(created).await)
    }

    pub async fn list_users(&self, query: ListUsersQuery) -> Result<PaginatedResponse<UserResponse>> {
        let page = query.page.unwrap_or(1);
        let size = query.size.unwrap_or(10);

        let (users, total) = self.repository.find_all(
            query.role_id,
            query.keyword,
            page,
            size,
        ).await?;

        let mut data = Vec::new();
        for user in users {
            data.push(self.to_response(user).await);
        }

        let total_pages = if total == 0 { 1 } else { ((total as f64) / (size as f64)).ceil() as u32 };

        Ok(PaginatedResponse {
            data,
            pagination: PaginationMeta {
                page,
                size,
                total,
                total_pages,
            },
        })
    }

    pub async fn get_user(&self, id: i32) -> Result<UserResponse> {
        let user = self.repository.find_by_id(id).await?
            .ok_or_else(|| anyhow::anyhow!("User not found"))?;
        Ok(self.to_response(user).await)
    }

    pub async fn update_user(&self, id: i32, req: UpdateUserRequest) -> Result<UserResponse> {
        let existing = self.repository.find_by_id(id).await?
            .ok_or_else(|| anyhow::anyhow!("User not found"))?;

        let end_date = req.end_date;

        let user = User {
            id,
            fullname: req.fullname,
            email: req.email,
            password: existing.password,
            no_siswa: existing.no_siswa,
            city: req.city,
            phone_num: req.phone_num,
            start_date: existing.start_date,
            end_date,
            role_id: req.role_id,
            status: req.status,
            lesson_time: req.lesson_time,
            gender: req.gender,
            status_pembayaran: req.status_pembayaran,
            kekurangan: req.kekurangan,
            image: existing.image,
            last_login: existing.last_login,
            paket_a1: existing.paket_a1,
            paket_a2: existing.paket_a2,
            paket_b1: existing.paket_b1,
            paket_b2: existing.paket_b2,
            paket_mini_sinif: existing.paket_mini_sinif,
        };

        let updated = self.repository.update(id, &user).await?;
        Ok(self.to_response(updated).await)
    }

    pub async fn delete_user(&self, id: i32) -> Result<()> {
        self.repository.delete(id).await?;
        Ok(())
    }

    async fn to_response(&self, user: User) -> UserResponse {
        let role = match user.role_id {
            1 => "Admin",
            2 => "A-1",
            3 => "A-2",
            4 => "B-1",
            5 => "B-2",
            6 => "DENEME",
            _ => "Unknown",
        }.to_string();

        UserResponse {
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
        }
    }
}
