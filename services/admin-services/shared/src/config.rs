use std::env;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub db_max_connections: u32,
    pub jwt_secret: String,
    pub jwt_ttl_hours: i64,
    pub cookie_name: String,
    pub cookie_secure: bool,
    pub upload_dir: PathBuf,
    pub max_upload_bytes: usize,
    pub cors_origin: Option<String>,
    pub seed_admin_username: Option<String>,
    pub seed_admin_password: Option<String>,
    pub seed_admin_full_name: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("PORT")
            .unwrap_or_else(|_| "8002".to_string())
            .parse::<u16>()
            .map_err(|_| "PORT must be a valid u16".to_string())?;

        let database_url = env::var("DATABASE_URL")
            .map_err(|_| "DATABASE_URL environment variable is required".to_string())?;

        let db_max_connections = env::var("DB_MAX_CONNECTIONS")
            .unwrap_or_else(|_| "8".to_string())
            .parse::<u32>()
            .unwrap_or(8);

        let jwt_secret = env::var("JWT_SECRET")
            .map_err(|_| "JWT_SECRET environment variable is required".to_string())?;
        if jwt_secret.len() < 16 {
            return Err("JWT_SECRET must be at least 16 characters long".to_string());
        }

        let jwt_ttl_hours = env::var("JWT_TTL_HOURS")
            .unwrap_or_else(|_| "12".to_string())
            .parse::<i64>()
            .unwrap_or(12);

        let cookie_name = env::var("ADMIN_COOKIE_NAME")
            .unwrap_or_else(|_| "recursion_admin_token".to_string());

        let cookie_secure = env::var("COOKIE_SECURE")
            .unwrap_or_else(|_| "false".to_string())
            .eq_ignore_ascii_case("true");

        let upload_dir = PathBuf::from(
            env::var("UPLOAD_DIR").unwrap_or_else(|_| "/uploads".to_string()),
        );

        let max_upload_bytes = env::var("MAX_UPLOAD_BYTES")
            .unwrap_or_else(|_| (5 * 1024 * 1024).to_string())
            .parse::<usize>()
            .unwrap_or(5 * 1024 * 1024);

        let cors_origin = env::var("CORS_ORIGIN").ok().filter(|s| !s.trim().is_empty());

        let seed_admin_username = env::var("SEED_ADMIN_USERNAME")
            .ok()
            .filter(|s| !s.trim().is_empty());
        let seed_admin_password = env::var("SEED_ADMIN_PASSWORD")
            .ok()
            .filter(|s| !s.is_empty());
        let seed_admin_full_name = env::var("SEED_ADMIN_FULL_NAME")
            .unwrap_or_else(|_| "Ban Tổ Chức".to_string());

        Ok(Self {
            host,
            port,
            database_url,
            db_max_connections,
            jwt_secret,
            jwt_ttl_hours,
            cookie_name,
            cookie_secure,
            upload_dir,
            max_upload_bytes,
            cors_origin,
            seed_admin_username,
            seed_admin_password,
            seed_admin_full_name,
        })
    }
}

