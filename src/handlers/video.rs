use actix_web::{web, HttpResponse, Responder};
use validator::Validate;
use crate::models::{CreateVideoRequest, UpdateVideoRequest, VideoResponse, ListVideoQuery};
use crate::services::VideoService;
use crate::AppState;

#[utoipa::path(
    post,
    path = "/api/admin/videos",
    tag = "Admin - Video Management",
    request_body = CreateVideoRequest,
    responses(
        (status = 201, description = "Video created successfully", body = VideoResponse),
        (status = 400, description = "Bad request"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn create_video(
    state: web::Data<AppState>,
    req: web::Json<CreateVideoRequest>,
) -> impl Responder {
    match req.validate() {
        Ok(_) => {},
        Err(e) => return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        })),
    }

    let service = VideoService::new(state.video_repository.clone());

    match service.create_video(req.into_inner()).await {
        Ok(video) => HttpResponse::Created().json(video),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/videos",
    tag = "Admin - Video Management",
    params(
        ("lesson_id" = Option<i32>, Query, description = "Filter by lesson ID"),
        ("topik" = Option<String>, Query, description = "Filter by topic (Ders/Ek Videolar)"),
        ("keyword" = Option<String>, Query, description = "Search by title or description"),
        ("page" = Option<u32>, Query, description = "Page number (default: 1)"),
        ("size" = Option<u32>, Query, description = "Page size (default: 10)")
    ),
    responses(
        (status = 200, description = "List of videos"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn list_videos(
    state: web::Data<AppState>,
    query: web::Query<ListVideoQuery>,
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
    path = "/api/admin/videos/{id}",
    tag = "Admin - Video Management",
    params(
        ("id" = i32, Path, description = "Video ID")
    ),
    responses(
        (status = 200, description = "Video details", body = VideoResponse),
        (status = 404, description = "Video not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn get_video(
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
    put,
    path = "/api/admin/videos/{id}",
    tag = "Admin - Video Management",
    params(
        ("id" = i32, Path, description = "Video ID")
    ),
    request_body = UpdateVideoRequest,
    responses(
        (status = 200, description = "Video updated successfully", body = VideoResponse),
        (status = 400, description = "Bad request"),
        (status = 404, description = "Video not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn update_video(
    state: web::Data<AppState>,
    path: web::Path<i32>,
    req: web::Json<UpdateVideoRequest>,
) -> impl Responder {
    let id = path.into_inner();

    match req.validate() {
        Ok(_) => {},
        Err(e) => return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        })),
    }

    let service = VideoService::new(state.video_repository.clone());

    match service.update_video(id, req.into_inner()).await {
        Ok(video) => HttpResponse::Ok().json(video),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    delete,
    path = "/api/admin/videos/{id}",
    tag = "Admin - Video Management",
    params(
        ("id" = i32, Path, description = "Video ID")
    ),
    responses(
        (status = 204, description = "Video deleted successfully"),
        (status = 404, description = "Video not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn delete_video(
    state: web::Data<AppState>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();
    let service = VideoService::new(state.video_repository.clone());

    match service.delete_video(id).await {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}
