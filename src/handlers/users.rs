use actix_web::{web, HttpResponse, Responder};
use validator::Validate;
use crate::models::{CreateUserRequest, UpdateUserRequest, ListUsersQuery, UserResponse};
use crate::services::UserService;
use crate::AppState;

#[utoipa::path(
    post,
    path = "/api/admin/users",
    tag = "Admin - User Management",
    request_body = CreateUserRequest,
    responses(
        (status = 201, description = "User created successfully", body = UserResponse),
        (status = 400, description = "Bad request"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn create_user(
    state: web::Data<AppState>,
    req: web::Json<CreateUserRequest>,
) -> impl Responder {
    match req.validate() {
        Ok(_) => {},
        Err(e) => return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        })),
    }

    let service = UserService::new(state.user_repository.clone());

    match service.create_user(req.into_inner()).await {
        Ok(user) => HttpResponse::Created().json(user),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/users",
    tag = "Admin - User Management",
    params(
        ("role_id" = Option<i32>, Query, description = "Filter by role ID"),
        ("keyword" = Option<String>, Query, description = "Search by email or student number"),
        ("page" = Option<u32>, Query, description = "Page number (default: 1)"),
        ("size" = Option<u32>, Query, description = "Page size (default: 10)")
    ),
    responses(
        (status = 200, description = "List of users"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn list_users(
    state: web::Data<AppState>,
    query: web::Query<ListUsersQuery>,
) -> impl Responder {
    let service = UserService::new(state.user_repository.clone());

    match service.list_users(query.into_inner()).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/users/{id}",
    tag = "Admin - User Management",
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User details", body = UserResponse),
        (status = 404, description = "User not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn get_user(
    state: web::Data<AppState>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();
    let service = UserService::new(state.user_repository.clone());

    match service.get_user(id).await {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    put,
    path = "/api/admin/users/{id}",
    tag = "Admin - User Management",
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    request_body = UpdateUserRequest,
    responses(
        (status = 200, description = "User updated successfully", body = UserResponse),
        (status = 400, description = "Bad request"),
        (status = 404, description = "User not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn update_user(
    state: web::Data<AppState>,
    path: web::Path<i32>,
    req: web::Json<UpdateUserRequest>,
) -> impl Responder {
    let id = path.into_inner();

    match req.validate() {
        Ok(_) => {},
        Err(e) => return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        })),
    }

    let service = UserService::new(state.user_repository.clone());

    match service.update_user(id, req.into_inner()).await {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[utoipa::path(
    delete,
    path = "/api/admin/users/{id}",
    tag = "Admin - User Management",
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 204, description = "User deleted successfully"),
        (status = 404, description = "User not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn delete_user(
    state: web::Data<AppState>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();
    let service = UserService::new(state.user_repository.clone());

    match service.delete_user(id).await {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => HttpResponse::NotFound().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}
