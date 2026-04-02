use actix_web::{web, App, HttpServer, middleware as actix_middleware};
use actix_cors::Cors;
use actix_files::Files;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use mongodb::Database;

mod config;
mod db;
mod models;
mod handlers;
mod services;
mod repositories;
mod middleware;

use models::{
    CreateUserRequest, UpdateUserRequest, ListUsersQuery, UserResponse, PaginatedResponse,
    LoginRequest, LoginResponse,
    CreateAudioRequest, UpdateAudioRequest, AudioResponse, ListAudioQuery,
    CreateVideoRequest, UpdateVideoRequest, VideoResponse, ListVideoQuery,
    CreateHandbookRequest, UpdateHandbookRequest, HandbookResponse, ListHandbookQuery,
};
use handlers::{users, audio, video, handbook, auth, health, public, debug, user_dinleme};
use repositories::{UserRepository, AudioRepository, VideoRepository, HandbookRepository};

#[derive(OpenApi)]
#[openapi(
    paths(
        health::health_check,
        auth::login,
        // User management
        users::create_user,
        users::list_users,
        users::get_user,
        users::update_user,
        users::delete_user,
        // Audio management
        audio::create_audio,
        audio::list_audio,
        audio::get_audio,
        audio::update_audio,
        audio::delete_audio,
        // Video management
        video::create_video,
        video::list_videos,
        video::get_video,
        video::update_video,
        video::delete_video,
        // Handbook management
        handbook::create_handbook,
        handbook::list_handbooks,
        handbook::get_handbook,
        handbook::update_handbook,
        handbook::delete_handbook,
        // Public endpoints
        public::list_public_audio,
        public::get_public_audio,
        public::list_public_videos,
        public::get_public_video,
        public::list_public_handbooks,
        public::get_public_handbook,
    ),
    components(
        schemas(
            CreateUserRequest,
            UpdateUserRequest,
            ListUsersQuery,
            UserResponse,
            PaginatedResponse<UserResponse>,
            LoginRequest,
            LoginResponse,
            CreateAudioRequest,
            UpdateAudioRequest,
            AudioResponse,
            ListAudioQuery,
            PaginatedResponse<AudioResponse>,
            CreateVideoRequest,
            UpdateVideoRequest,
            VideoResponse,
            ListVideoQuery,
            PaginatedResponse<VideoResponse>,
            CreateHandbookRequest,
            UpdateHandbookRequest,
            HandbookResponse,
            ListHandbookQuery,
            PaginatedResponse<HandbookResponse>,
            health::HealthResponse,
            crate::models::PaginationMeta,
        )
    ),
    tags(
        (name = "Health", description = "Health check endpoints"),
        (name = "Authentication", description = "Login/logout endpoints"),
        (name = "Admin - User Management", description = "Admin CRUD operations for students"),
        (name = "Admin - Audio Management", description = "Admin CRUD operations for audio materials"),
        (name = "Admin - Video Management", description = "Admin CRUD operations for video materials"),
        (name = "Admin - Handbook Management", description = "Admin CRUD operations for handbooks"),
        (name = "Public Materials", description = "Public endpoints for students to access learning materials")
    ),
    info(
        title = "Merhaba OBS API",
        version = "1.0.0",
        description = "API untuk manajemen siswa dan materi pembelajaran sistem Merhaba (Turkish Language Learning)",
        contact(
            name = "Merhaba Team",
        )
    )
)]
struct ApiDoc;

pub struct AppState {
    pub mongo_db: Database,
    pub user_repository: UserRepository,
    pub audio_repository: AudioRepository,
    pub video_repository: VideoRepository,
    pub handbook_repository: HandbookRepository,
    pub jwt_secret: String,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
    env_logger::init();

    let config = config::Config::from_env();

    log::info!("Connecting to database...");
    let mongo_db = db::create_mongo_db(&config.mongo_uri, &config.mongo_db)
        .await
        .expect("Failed to connect to MongoDB");

    let user_repository = UserRepository::new(mongo_db.clone());
    let audio_repository = AudioRepository::new(mongo_db.clone());
    let video_repository = VideoRepository::new(mongo_db.clone());
    let handbook_repository = HandbookRepository::new(mongo_db.clone());

    let app_state = web::Data::new(AppState {
        mongo_db,
        user_repository,
        audio_repository,
        video_repository,
        handbook_repository,
        jwt_secret: config.jwt_secret,
    });

    let bind_address = format!("{}:{}", config.host, config.port);
    log::info!("Starting Merhaba OBS API server at http://{}", bind_address);
    log::info!("Swagger UI available at http://{}/swagger-ui/", bind_address);

    HttpServer::new(move || {
        let cors = Cors::permissive();

        App::new()
            .wrap(cors)
            .wrap(actix_middleware::Logger::default())
            .wrap(actix_middleware::Compress::default())
            .app_data(web::PayloadConfig::new(32 * 1024 * 1024))
            .app_data(web::JsonConfig::default().limit(1024 * 1024))
            .app_data(app_state.clone())
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi()),
            )
            // Health & Auth
            .route("/health", web::get().to(health::health_check))
            .route("/debug/users", web::get().to(debug::list_all_users))
            .route("/debug/search", web::get().to(debug::search_users))
            .route("/debug/user/{fullname}", web::get().to(debug::find_user_by_fullname))
            .route("/debug/reset-password/{fullname}", web::post().to(debug::reset_user_password))
            .route("/debug/create-admin", web::post().to(debug::create_admin_user))
            .route("/api/auth/login", web::post().to(auth::login))
            // User — Dinleme (JWT)
            .route("/api/user/dinleme-index", web::get().to(user_dinleme::get_dinleme_index))
            .route(
                "/api/user/dinleme/sublesson/{id}",
                web::get().to(user_dinleme::get_dinleme_sublesson_detail),
            )
            // Admin - User Management
            .route("/api/admin/users", web::get().to(users::list_users))
            .route("/api/admin/users", web::post().to(users::create_user))
            .route("/api/admin/users/{id}", web::get().to(users::get_user))
            .route("/api/admin/users/{id}", web::put().to(users::update_user))
            .route("/api/admin/users/{id}", web::delete().to(users::delete_user))
            // Admin - Audio Management
            .route("/api/admin/audio", web::get().to(audio::list_audio))
            .route("/api/admin/audio", web::post().to(audio::create_audio))
            .route("/api/admin/audio/{id}", web::get().to(audio::get_audio))
            .route("/api/admin/audio/{id}", web::put().to(audio::update_audio))
            .route("/api/admin/audio/{id}", web::delete().to(audio::delete_audio))
            // Admin - Video Management
            .route("/api/admin/videos", web::get().to(video::list_videos))
            .route("/api/admin/videos", web::post().to(video::create_video))
            .route("/api/admin/videos/{id}", web::get().to(video::get_video))
            .route("/api/admin/videos/{id}", web::put().to(video::update_video))
            .route("/api/admin/videos/{id}", web::delete().to(video::delete_video))
            // Admin - Handbook Management
            .route("/api/admin/handbooks", web::get().to(handbook::list_handbooks))
            .route("/api/admin/handbooks", web::post().to(handbook::create_handbook))
            .route("/api/admin/handbooks/{id}", web::get().to(handbook::get_handbook))
            .route("/api/admin/handbooks/{id}", web::put().to(handbook::update_handbook))
            .route("/api/admin/handbooks/{id}", web::delete().to(handbook::delete_handbook))
            // Public endpoints for students
            .route("/api/audio", web::get().to(public::list_public_audio))
            .route("/api/audio/{id}", web::get().to(public::get_public_audio))
            .route("/api/videos", web::get().to(public::list_public_videos))
            .route("/api/videos/{id}", web::get().to(public::get_public_video))
            .route("/api/handbooks", web::get().to(public::list_public_handbooks))
            .route("/api/handbooks/{id}", web::get().to(public::get_public_handbook))
            // Static file serving
            .service(Files::new("/uploads", "./uploads").show_files_listing())
    })
    .bind(&bind_address)?
    .run()
    .await
}
