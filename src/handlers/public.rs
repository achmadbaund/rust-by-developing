use actix_web::{web, HttpResponse, Responder};
use crate::services::{AudioService, VideoService, HandbookService};
use crate::AppState;

// Public endpoints for students (no auth required)

#[utoipa::path(
    get,
    path = "/api/audio",
    tag = "Public Materials",
    params(
        ("user_sub_lesson_id" = Option<i32>, Query, description = "Filter by sub-lesson ID"),
        ("keyword" = Option<String>, Query, description = "Search by title or subtitle"),
        ("page" = Option<u32>, Query, description = "Page number (default: 1)"),
        ("size" = Option<u32>, Query, description = "Page size (default: 10)")
    ),
    responses(
        (status = 200, description = "List of audio files"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn list_public_audio(
    state: web::Data<AppState>,
    query: web::Query<crate::models::ListAudioQuery>,
) -> impl Responder {
    let service = AudioService::new(state.audio_repository.clone());

    match service.list_audios(query.into_inner()).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    get,
    path = "/api/audio/{id}",
    tag = "Public Materials",
    params(
        ("id" = i32, Path, description = "Audio ID")
    ),
    responses(
        (status = 200, description = "Audio details"),
        (status = 404, description = "Audio not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_public_audio(
    state: web::Data<AppState>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();
    let service = AudioService::new(state.audio_repository.clone());

    match service.get_audio(id).await {
        Ok(audio) => HttpResponse::Ok().json(audio),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    get,
    path = "/api/videos",
    tag = "Public Materials",
    params(
        ("lesson_id" = Option<i32>, Query, description = "Filter by lesson ID"),
        ("topik" = Option<String>, Query, description = "Filter by topic"),
        ("keyword" = Option<String>, Query, description = "Search by title or description"),
        ("page" = Option<u32>, Query, description = "Page number (default: 1)"),
        ("size" = Option<u32>, Query, description = "Page size (default: 10)")
    ),
    responses(
        (status = 200, description = "List of videos"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn list_public_videos(
    state: web::Data<AppState>,
    query: web::Query<crate::models::ListVideoQuery>,
) -> impl Responder {
    let service = VideoService::new(state.video_repository.clone());

    match service.list_videos(query.into_inner()).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    get,
    path = "/api/videos/{id}",
    tag = "Public Materials",
    params(
        ("id" = i32, Path, description = "Video ID")
    ),
    responses(
        (status = 200, description = "Video details"),
        (status = 404, description = "Video not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_public_video(
    state: web::Data<AppState>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();
    let service = VideoService::new(state.video_repository.clone());

    match service.get_video(id).await {
        Ok(video) => HttpResponse::Ok().json(video),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    get,
    path = "/api/handbooks",
    tag = "Public Materials",
    params(
        ("lesson_id" = Option<i32>, Query, description = "Filter by lesson ID"),
        ("keyword" = Option<String>, Query, description = "Search by title or description"),
        ("page" = Option<u32>, Query, description = "Page number (default: 1)"),
        ("size" = Option<u32>, Query, description = "Page size (default: 10)")
    ),
    responses(
        (status = 200, description = "List of handbooks"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn list_public_handbooks(
    state: web::Data<AppState>,
    query: web::Query<crate::models::ListHandbookQuery>,
) -> impl Responder {
    let service = HandbookService::new(state.handbook_repository.clone());

    match service.list_handbooks(query.into_inner()).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    get,
    path = "/api/handbooks/{id}",
    tag = "Public Materials",
    params(
        ("id" = i32, Path, description = "Handbook ID")
    ),
    responses(
        (status = 200, description = "Handbook details"),
        (status = 404, description = "Handbook not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_public_handbook(
    state: web::Data<AppState>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();
    let service = HandbookService::new(state.handbook_repository.clone());

    match service.get_handbook(id).await {
        Ok(handbook) => HttpResponse::Ok().json(handbook),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}
