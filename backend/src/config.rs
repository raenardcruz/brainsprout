use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub database_url: String,
    pub port: u16,
    pub jwt_secret: String,
    pub app_encryption_key: String,
    pub images_dir: String,
    pub storage_dir: String,
    pub frontend_origin: String,
    pub gemini_api_key_fallback: Option<String>,
    pub admin_username: Option<String>,
    pub admin_email: Option<String>,
    pub admin_password: Option<String>,
    pub admin_display_name: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        dotenvy::dotenv().ok();

        let database_url = env::var("DATABASE_URL")
            .map_err(|_| "DATABASE_URL is required in .env or environment".to_string())?;
        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(8080);
        let jwt_secret = env::var("JWT_SECRET")
            .unwrap_or_else(|_| "brainsprout-dev-jwt-secret-change-in-prod".to_string());
        let app_encryption_key = env::var("APP_ENCRYPTION_KEY")
            .unwrap_or_else(|_| "brainsprout-dev-aes-key-change-in-prod".to_string());
        let images_dir = env::var("IMAGES_DIR").unwrap_or_else(|_| "./storage/images".to_string());
        let storage_dir = env::var("STORAGE_DIR").unwrap_or_else(|_| {
            std::path::Path::new(&images_dir)
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "./storage".to_string())
        });
        let frontend_origin =
            env::var("FRONTEND_ORIGIN").unwrap_or_else(|_| "http://localhost:5173".to_string());

        let gemini_api_key_fallback = non_empty_env("GEMINI_API_KEY");
        let admin_username = non_empty_env("ADMIN_USERNAME");
        let admin_email = non_empty_env("ADMIN_EMAIL");
        let admin_password = non_empty_env("ADMIN_PASSWORD");
        let admin_display_name =
            non_empty_env("ADMIN_DISPLAY_NAME").unwrap_or_else(|| "Admin".to_string());

        Ok(Self {
            database_url,
            port,
            jwt_secret,
            app_encryption_key,
            images_dir,
            storage_dir,
            frontend_origin,
            gemini_api_key_fallback,
            admin_username,
            admin_email,
            admin_password,
            admin_display_name,
        })
    }
}

fn non_empty_env(key: &str) -> Option<String> {
    env::var(key).ok().and_then(|v| {
        let trimmed = v.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}
