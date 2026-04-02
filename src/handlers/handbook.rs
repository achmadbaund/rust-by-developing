use actix_web::{web, HttpResponse, Responder};
use validator::Validate;
use crate::models::{CreateHandbookRequest, UpdateHandbookRequest, HandbookResponse, ListHandbookQuery};
use crate::services::HandbookService;
use crate::AppState;

#[utoipa::path(
    post,
    path = "/api/admin/handbooks",
    tag = "Admin - Handbook Management",
    request_body = CreateHandbookRequest,
    responses(
        (status = 201, description = "Handbook created successfully", body = HandbookResponse),
        (status = 400, description = "Bad request"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn create_handbook(
    state: web::Data<AppState>,
    req: web::Json<CreateHandbookRequest>,
) -> impl Responder {
    match req.validate() {
        Ok(_) => {},
        Err(e) => return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        })),
    }

    let service = HandbookService::new(state.handbook_repository.clone());

    match service.create_handbook(req.into_inner(), None).await {
        Ok(handbook) => HttpResponse::Created().json(handbook),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/handbooks",
    tag = "Admin - Handbook Management",
    params(
        ("lesson_id" = Option<i32>, Query, description = "Filter by lesson ID"),
        ("keyword" = Option<String>, Query, description = "Search by title or description"),
        ("page" = Option<u32>, Query, description = "Page number (default: 1)"),
        ("size" = Option<u32>, Query, description = "Page size (default: 10)")
    ),
    responses(
        (status = 200, description = "List of handbooks"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn list_handbooks(
    state: web::Data<AppState>,
    query: web::Query<ListHandbookQuery>,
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
    path = "/api/admin/handbooks/{id}",
    tag = "Admin - Handbook Management",
    params(
        ("id" = i32, Path, description = "Handbook ID")
    ),
    responses(
        (status = 200, description = "Handbook details", body = HandbookResponse),
        (status = 404, description = "Handbook not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn get_handbook(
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

#[utoipa::path(
    put,
    path = "/api/admin/handbooks/{id}",
    tag = "Admin - Handbook Management",
    params(
        ("id" = i32, Path, description = "Handbook ID")
    ),
    request_body = UpdateHandbookRequest,
    responses(
        (status = 200, description = "Handbook updated successfully", body = HandbookResponse),
        (status = 400, description = "Bad request"),
        (status = 404, description = "Handbook not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn update_handbook(
    state: web::Data<AppState>,
    path: web::Path<i32>,
    req: web::Json<UpdateHandbookRequest>,
) -> impl Responder {
    let id = path.into_inner();

    match req.validate() {
        Ok(_) => {},
        Err(e) => return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        })),
    }

    let service = HandbookService::new(state.handbook_repository.clone());

    match service.update_handbook(id, req.into_inner(), None).await {
        Ok(handbook) => HttpResponse::Ok().json(handbook),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    delete,
    path = "/api/admin/handbooks/{id}",
    tag = "Admin - Handbook Management",
    params(
        ("id" = i32, Path, description = "Handbook ID")
    ),
    responses(
        (status = 204, description = "Handbook deleted successfully"),
        (status = 404, description = "Handbook not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn delete_handbook(
    state: web::Data<AppState>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();
    let service = HandbookService::new(state.handbook_repository.clone());

    match service.delete_handbook(id).await {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}
