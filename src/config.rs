use std::env;

pub struct Config {
    pub mongo_uri: String,
    pub mongo_db: String,
    pub jwt_secret: String,
    pub host: String,
    pub port: u16,
    pub max_file_size: usize,
    pub upload_dir: String,
}

impl Config {
    pub fn from_env() -> Self {
        dotenv::dotenv().ok();

        Config {
            mongo_uri: env::var("MONGO_URI").expect("MONGO_URI must be set"),
            mongo_db: env::var("MONGO_DB").unwrap_or_else(|_| "merhaba".to_string()),
            jwt_secret: env::var("JWT_SECRET")
                .unwrap_or_else(|_| "secret-key-change-in-production".to_string()),
            host: env::var("HOST")
                .unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .unwrap_or(8080),
            max_file_size: env::var("MAX_FILE_SIZE")
                .unwrap_or_else(|_| "10485760".to_string())
                .parse()
                .unwrap_or(10 * 1024 * 1024), // 10MB default
            upload_dir: env::var("UPLOAD_DIR")
                .unwrap_or_else(|_| "./uploads".to_string()),
        }
    }
}
