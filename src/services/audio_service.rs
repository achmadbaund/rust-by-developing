use crate::models::{Audio, CreateAudioRequest, UpdateAudioRequest, AudioResponse, ListAudioQuery, PaginatedResponse, PaginationMeta, AudioWithDetails};
use crate::repositories::AudioRepository;
use anyhow::Result;

pub struct AudioService {
    repository: AudioRepository,
}

impl AudioService {
    pub fn new(repository: AudioRepository) -> Self {
        Self { repository }
    }

    pub async fn create_audio(&self, req: CreateAudioRequest, audio_file: String) -> Result<AudioResponse> {
        let audio = Audio {
            id: 0,
            user_sub_lesson_id: req.user_sub_lesson_id,
            judul: req.judul.clone(),
            sub_judul: req.sub_judul,
            dialog: req.dialog,
            kelimeler: req.kelimeler,
            audio: audio_file,
            created: Some(chrono::Utc::now().naive_utc().to_string()),
            updated: Some(chrono::Utc::now().naive_utc().to_string()),
        };

        let created = self.repository.create(&audio).await?;
        Ok(self.to_response_from_details(created).await)
    }

    pub async fn list_audios(&self, query: ListAudioQuery) -> Result<PaginatedResponse<AudioResponse>> {
        let page = query.page.unwrap_or(1);
        let size = query.size.unwrap_or(10);

        let (audios, total) = self.repository.find_all(
            query.user_sub_lesson_id,
            query.keyword,
            page,
            size,
        ).await?;

        let mut data = Vec::new();
        for audio in audios {
            data.push(self.to_response_from_details(audio).await);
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

    pub async fn get_audio(&self, id: i32) -> Result<AudioResponse> {
        let audio = self.repository.find_by_id(id).await?
            .ok_or_else(|| anyhow::anyhow!("Audio not found"))?;
        Ok(self.to_response_from_details(audio).await)
    }

    pub async fn update_audio(&self, id: i32, req: UpdateAudioRequest, audio_file: Option<String>) -> Result<AudioResponse> {
        let existing = self.repository.find_by_id(id).await?
            .ok_or_else(|| anyhow::anyhow!("Audio not found"))?;

        let audio_file = audio_file.unwrap_or_else(|| existing.audio.clone());

        let audio = Audio {
            id,
            user_sub_lesson_id: req.user_sub_lesson_id,
            judul: req.judul,
            sub_judul: req.sub_judul,
            dialog: req.dialog,
            kelimeler: req.kelimeler,
            audio: audio_file,
            created: existing.created,
            updated: Some(chrono::Utc::now().naive_utc().to_string()),
        };

        let updated = self.repository.update(id, &audio).await?;
        Ok(self.to_response_from_details(updated).await)
    }

    pub async fn delete_audio(&self, id: i32) -> Result<()> {
        self.repository.delete(id).await?;
        Ok(())
    }

    async fn to_response_from_details(&self, audio: AudioWithDetails) -> AudioResponse {
        AudioResponse {
            id: audio.id,
            user_sub_lesson_id: audio.user_sub_lesson_id,
            sub_lesson_title: audio.sub_lesson_title,
            judul: audio.judul,
            sub_judul: audio.sub_judul,
            dialog: audio.dialog,
            kelimeler: audio.kelimeler,
            audio_url: format!("/uploads/audio/{}", audio.audio),
            created: audio.created,
            updated: audio.updated,
        }
    }
}
