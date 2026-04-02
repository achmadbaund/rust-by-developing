pub mod config;
pub mod db;
pub mod models;
pub mod handlers;
pub mod services;
pub mod repositories;
pub mod middleware;

use mongodb::Database;
use crate::repositories::{UserRepository, AudioRepository, VideoRepository, HandbookRepository};

pub struct AppState {
    pub mongo_db: Database,
    pub user_repository: UserRepository,
    pub audio_repository: AudioRepository,
    pub video_repository: VideoRepository,
    pub handbook_repository: HandbookRepository,
    pub jwt_secret: String,
}
