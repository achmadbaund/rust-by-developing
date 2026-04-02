use actix_web::{web, HttpResponse, Responder};

use crate::middleware::AuthenticatedUser;
use crate::models::DinlemeSubLessonDetailResponse;
use crate::services::DinlemeUserService;
use crate::AppState;

/// GET /api/user/dinleme-index — daftar lesson + sub-lesson (Bearer JWT).
pub async fn get_dinleme_index(
    auth: AuthenticatedUser,
    state: web::Data<AppState>,
) -> impl Responder {
    if auth.user_id <= 0 {
        return HttpResponse::Unauthorized().json(serde_json::json!({ "error": "Invalid session" }));
    }

    let user = match state.user_repository.find_by_id(auth.user_id).await {
        Ok(Some(u)) => u,
        Ok(None) => {
            return HttpResponse::NotFound().json(serde_json::json!({ "error": "User not found" }));
        }
        Err(e) => {
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({ "error": e.to_string() }));
        }
    };

    match DinlemeUserService::build_index(&state.mongo_db, &user).await {
        Ok(body) => HttpResponse::Ok().json(body),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({ "error": e.to_string() })),
    }
}

/// GET /api/user/dinleme/sublesson/{id} — detail seperti `listening_details.php` (semua audio sub-lesson).
pub async fn get_dinleme_sublesson_detail(
    auth: AuthenticatedUser,
    state: web::Data<AppState>,
    path: web::Path<i32>,
) -> impl Responder {
    let sub_lesson_id = path.into_inner();

    let user = match state.user_repository.find_by_id(auth.user_id).await {
        Ok(Some(u)) => u,
        Ok(None) => {
            return HttpResponse::NotFound().json(serde_json::json!({ "error": "User not found" }));
        }
        Err(e) => {
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({ "error": e.to_string() }));
        }
    };

    let can = match DinlemeUserService::user_can_access_sub_lesson(&state.mongo_db, &user, sub_lesson_id).await {
        Ok(v) => v,
        Err(e) => {
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({ "error": e.to_string() }));
        }
    };

    if !can {
        return HttpResponse::Forbidden().json(serde_json::json!({
            "error": "Anda tidak memiliki akses ke sub-lesson ini"
        }));
    }

    let title = match DinlemeUserService::sub_lesson_title(&state.mongo_db, sub_lesson_id).await {
        Ok(Some(t)) => t,
        Ok(None) => {
            return HttpResponse::NotFound().json(serde_json::json!({ "error": "Sub-lesson tidak ditemukan" }));
        }
        Err(e) => {
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({ "error": e.to_string() }));
        }
    };

    let rows = match state.audio_repository.find_by_sub_lesson_id(sub_lesson_id).await {
        Ok(v) => v,
        Err(e) => {
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({ "error": e.to_string() }));
        }
    };

    let audios: Vec<_> = rows
        .into_iter()
        .map(DinlemeUserService::audio_with_details_to_response)
        .collect();

    HttpResponse::Ok().json(DinlemeSubLessonDetailResponse {
        sub_lesson_id,
        sub_lesson_title: title,
        audios,
    })
}
