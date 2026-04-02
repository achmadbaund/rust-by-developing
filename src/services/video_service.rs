use crate::models::{Video, CreateVideoRequest, UpdateVideoRequest, VideoResponse, ListVideoQuery, PaginatedResponse, PaginationMeta, VideoWithDetails};
use crate::repositories::VideoRepository;
use anyhow::Result;

pub struct VideoService {
    repository: VideoRepository,
}

impl VideoService {
    pub fn new(repository: VideoRepository) -> Self {
        Self { repository }
    }

    pub async fn create_video(&self, req: CreateVideoRequest) -> Result<VideoResponse> {
        let video = Video {
            id: 0,
            lesson_id: req.lesson_id,
            topik: req.topik.clone(),
            title: req.title.clone(),
            description: req.description,
            link: req.link,
            is_active: Some(1),
        };

        let created = self.repository.create(&video).await?;
        Ok(self.to_response_from_details(created).await)
    }

    pub async fn list_videos(&self, query: ListVideoQuery) -> Result<PaginatedResponse<VideoResponse>> {
        let page = query.page.unwrap_or(1);
        let size = query.size.unwrap_or(10);

        let (videos, total) = self.repository.find_all(
            query.lesson_id,
            query.topik,
            query.keyword,
            page,
            size,
        ).await?;

        let mut data = Vec::new();
        for video in videos {
            data.push(self.to_response_from_details(video).await);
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

    pub async fn get_video(&self, id: i32) -> Result<VideoResponse> {
        let video = self.repository.find_by_id(id).await?
            .ok_or_else(|| anyhow::anyhow!("Video not found"))?;
        Ok(self.to_response_from_details(video).await)
    }

    pub async fn update_video(&self, id: i32, req: UpdateVideoRequest) -> Result<VideoResponse> {
        let video = Video {
            id,
            lesson_id: req.lesson_id,
            topik: req.topik,
            title: req.title,
            description: req.description,
            link: req.link,
            is_active: Some(1),
        };

        let updated = self.repository.update(id, &video).await?;
        Ok(self.to_response_from_details(updated).await)
    }

    pub async fn delete_video(&self, id: i32) -> Result<()> {
        self.repository.delete(id).await?;
        Ok(())
    }

    async fn to_response_from_details(&self, video: VideoWithDetails) -> VideoResponse {
        VideoResponse {
            id: video.id,
            lesson_id: video.lesson_id,
            lesson_name: video.lesson_name,
            topik: video.topik,
            title: video.title,
            description: video.description,
            link: video.link,
            is_active: video.is_active,
        }
    }
}
