use crate::models::{Handbook, CreateHandbookRequest, UpdateHandbookRequest, HandbookResponse, ListHandbookQuery, PaginatedResponse, PaginationMeta, HandbookWithDetails};
use crate::repositories::HandbookRepository;
use anyhow::Result;

pub struct HandbookService {
    repository: HandbookRepository,
}

impl HandbookService {
    pub fn new(repository: HandbookRepository) -> Self {
        Self { repository }
    }

    pub async fn create_handbook(&self, req: CreateHandbookRequest, cover_image: Option<String>) -> Result<HandbookResponse> {
        let handbook = Handbook {
            id: 0,
            lesson_id: req.lesson_id,
            title: req.title.clone(),
            description: req.description,
            link: req.link,
            gambar: cover_image,
            is_active: Some(1),
        };

        let created = self.repository.create(&handbook).await?;
        Ok(self.to_response_from_details(created).await)
    }

    pub async fn list_handbooks(&self, query: ListHandbookQuery) -> Result<PaginatedResponse<HandbookResponse>> {
        let page = query.page.unwrap_or(1);
        let size = query.size.unwrap_or(10);

        let (handbooks, total) = self.repository.find_all(
            query.lesson_id,
            query.keyword,
            page,
            size,
        ).await?;

        let mut data = Vec::new();
        for handbook in handbooks {
            data.push(self.to_response_from_details(handbook).await);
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

    pub async fn get_handbook(&self, id: i32) -> Result<HandbookResponse> {
        let handbook = self.repository.find_by_id(id).await?
            .ok_or_else(|| anyhow::anyhow!("Handbook not found"))?;
        Ok(self.to_response_from_details(handbook).await)
    }

    pub async fn update_handbook(&self, id: i32, req: UpdateHandbookRequest, cover_image: Option<String>) -> Result<HandbookResponse> {
        let existing = self.repository.find_by_id(id).await?
            .ok_or_else(|| anyhow::anyhow!("Handbook not found"))?;

        let cover_image = cover_image.or(existing.gambar);

        let handbook = Handbook {
            id,
            lesson_id: req.lesson_id,
            title: req.title,
            description: req.description,
            link: req.link,
            gambar: cover_image,
            is_active: Some(1),
        };

        let updated = self.repository.update(id, &handbook).await?;
        Ok(self.to_response_from_details(updated).await)
    }

    pub async fn delete_handbook(&self, id: i32) -> Result<()> {
        self.repository.delete(id).await?;
        Ok(())
    }

    async fn to_response_from_details(&self, handbook: HandbookWithDetails) -> HandbookResponse {
        HandbookResponse {
            id: handbook.id,
            lesson_id: handbook.lesson_id,
            lesson_name: handbook.lesson_name,
            title: handbook.title,
            description: handbook.description,
            link: handbook.link,
            image_url: handbook.gambar.map(|g| format!("/uploads/images/{}", g)),
            is_active: handbook.is_active,
        }
    }
}
