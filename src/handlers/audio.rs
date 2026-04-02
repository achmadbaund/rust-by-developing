use actix_web::{web, HttpResponse, Responder, Error};
use actix_multipart::Multipart;
use futures::TryStreamExt;
use validator::Validate;
use crate::models::{CreateAudioRequest, UpdateAudioRequest, AudioResponse, ListAudioQuery};
use crate::services::AudioService;
use crate::AppState;
use std::io::Write;

#[utoipa::path(
    post,
    path = "/api/admin/audio",
    tag = "Admin - Audio Management",
    request_body(content = CreateAudioRequest, description = "Audio data with file upload", content_type = "multipart/form-data"),
    responses(
        (status = 201, description = "Audio created successfully", body = AudioResponse),
        (status = 400, description = "Bad request"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn create_audio(
    state: web::Data<AppState>,
    mut payload: Multipart,
) -> impl Responder {
    let mut judul = String::new();
    let mut sub_judul = None;
    let mut dialog = None;
    let mut kelimeler = None;
    let mut user_sub_lesson_id = None;
    let mut audio_file = None;

    while let Some(mut field) = payload.try_next().await.unwrap_or(None) {
        let content_type = field.content_disposition();

        match content_type.get_name() {
            Some("judul") => {
                let mut value = String::new();
                while let Some(chunk) = field.try_next().await.unwrap_or(None) {
                    value.push_str(&String::from_utf8_lossy(&chunk));
                }
                judul = value;
            }
            Some("sub_judul") => {
                let mut value = String::new();
                while let Some(chunk) = field.try_next().await.unwrap_or(None) {
                    value.push_str(&String::from_utf8_lossy(&chunk));
                }
                sub_judul = Some(value);
            }
            Some("dialog") => {
                let mut value = String::new();
                while let Some(chunk) = field.try_next().await.unwrap_or(None) {
                    value.push_str(&String::from_utf8_lossy(&chunk));
                }
                dialog = Some(value);
            }
            Some("kelimeler") => {
                let mut value = String::new();
                while let Some(chunk) = field.try_next().await.unwrap_or(None) {
                    value.push_str(&String::from_utf8_lossy(&chunk));
                }
                kelimeler = Some(value);
            }
            Some("user_sub_lesson_id") => {
                let mut value = String::new();
                while let Some(chunk) = field.try_next().await.unwrap_or(None) {
                    value.push_str(&String::from_utf8_lossy(&chunk));
                }
                user_sub_lesson_id = Some(value.parse::<i32>().unwrap_or(0));
            }
            Some("audio") => {
                let filename = format!("{}.mp3", uuid::Uuid::new_v4());
                let filepath = format!("uploads/audio/{}", filename);

                if let Ok(mut file) = std::fs::File::create(&filepath) {
                    while let Some(chunk) = field.try_next().await.unwrap_or(None) {
                        let _ = file.write_all(&chunk);
                    }
                    audio_file = Some(filename);
                }
            }
            _ => {}
        }
    }

    let req = CreateAudioRequest {
        judul: judul.clone(),
        sub_judul: sub_judul.clone(),
        dialog: dialog.clone(),
        kelimeler: kelimeler.clone(),
        user_sub_lesson_id: user_sub_lesson_id.clone(),
    };

    match req.validate() {
        Ok(_) => {},
        Err(e) => return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        })),
    }

    let audio_file = audio_file.unwrap_or_else(|| {
        format!("{}.mp3", uuid::Uuid::new_v4())
    });

    let service = AudioService::new(state.audio_repository.clone());

    match service.create_audio(req, audio_file).await {
        Ok(audio) => HttpResponse::Created().json(audio),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/audio",
    tag = "Admin - Audio Management",
    params(
        ("user_sub_lesson_id" = Option<i32>, Query, description = "Filter by sub-lesson ID"),
        ("keyword" = Option<String>, Query, description = "Search by title or subtitle"),
        ("page" = Option<u32>, Query, description = "Page number (default: 1)"),
        ("size" = Option<u32>, Query, description = "Page size (default: 10)")
    ),
    responses(
        (status = 200, description = "List of audio files"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn list_audio(
    state: web::Data<AppState>,
    query: web::Query<ListAudioQuery>,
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
    path = "/api/admin/audio/{id}",
    tag = "Admin - Audio Management",
    params(
        ("id" = i32, Path, description = "Audio ID")
    ),
    responses(
        (status = 200, description = "Audio details", body = AudioResponse),
        (status = 404, description = "Audio not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn get_audio(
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
    put,
    path = "/api/admin/audio/{id}",
    tag = "Admin - Audio Management",
    params(
        ("id" = i32, Path, description = "Audio ID")
    ),
    request_body = UpdateAudioRequest,
    responses(
        (status = 200, description = "Audio updated successfully", body = AudioResponse),
        (status = 400, description = "Bad request"),
        (status = 404, description = "Audio not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn update_audio(
    state: web::Data<AppState>,
    path: web::Path<i32>,
    req: web::Json<UpdateAudioRequest>,
) -> impl Responder {
    let id = path.into_inner();

    match req.validate() {
        Ok(_) => {},
        Err(e) => return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        })),
    }

    let service = AudioService::new(state.audio_repository.clone());

    match service.update_audio(id, req.into_inner(), None).await {
        Ok(audio) => HttpResponse::Ok().json(audio),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    delete,
    path = "/api/admin/audio/{id}",
    tag = "Admin - Audio Management",
    params(
        ("id" = i32, Path, description = "Audio ID")
    ),
    responses(
        (status = 204, description = "Audio deleted successfully"),
        (status = 404, description = "Audio not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn delete_audio(
    state: web::Data<AppState>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();
    let service = AudioService::new(state.audio_repository.clone());

    match service.delete_audio(id).await {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}
