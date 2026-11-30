mod config;
mod crypto;
mod error;
mod middleware;
mod models;
mod routes;
mod services;
mod state;

use std::net::SocketAddr;

use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Path, State},
    http::{header, HeaderValue, Method, StatusCode},
    response::Response,
    routing::{delete, get, patch, post, put},
    Router,
};
use sqlx::postgres::PgPoolOptions;
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    services::ServeDir,
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

use crate::{
    config::AppConfig,
    crypto::hash_password,
    error::AppError,
    services::{generator::recover_interrupted_jobs, storage::get_r2_object},
    state::AppState,
};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "brainsprout_backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env().expect("Invalid configuration");

    tokio::fs::create_dir_all(&config.images_dir)
        .await
        .expect("Failed to create IMAGES_DIR");

    let pool = PgPoolOptions::new()
        .max_connections(15)
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to PostgreSQL (check DATABASE_URL in .env)");

    tracing::info!("Running PostgreSQL migrations...");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run database migrations");

    seed_initial_admin(&pool, &config)
        .await
        .expect("Failed to seed initial admin");

    recover_interrupted_jobs(&pool).await;

    let mut cors_origins: Vec<HeaderValue> = config
        .frontend_origin
        .split(',')
        .map(|s| s.trim().trim_end_matches('/'))
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<HeaderValue>().ok())
        .collect();

    if cors_origins.is_empty() {
        cors_origins.push(HeaderValue::from_static("http://localhost:5173"));
    }

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(cors_origins))
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            header::AUTHORIZATION,
            header::ACCEPT,
        ]);

    let images_dir = config.images_dir.clone();
    let port = config.port;
    let state = AppState::new(pool, config);

    let app = Router::new()
        .route("/api/health", get(routes::health::health))
        // Auth
        .route("/api/auth/register", post(routes::auth::register))
        .route("/api/auth/login", post(routes::auth::login))
        .route("/api/auth/logout", post(routes::auth::logout))
        .route("/api/auth/me", get(routes::auth::me))
        .route(
            "/api/auth/me/preferences",
            patch(routes::auth::update_preferences),
        )
        // Settings & Model Manager
        .route(
            "/api/settings",
            get(routes::settings::get_settings).put(routes::settings::update_settings),
        )
        .route(
            "/api/settings/test-gemini",
            post(routes::settings::test_gemini),
        )
        .route("/api/settings/test-r2", post(routes::settings::test_r2))
        .route(
            "/api/models",
            get(routes::settings::list_models).post(routes::settings::create_model),
        )
        .route(
            "/api/models/{id}",
            patch(routes::settings::update_model).delete(routes::settings::delete_model),
        )
        .route(
            "/api/models/discover",
            post(routes::settings::discover_gemini_models),
        )
        // Admin User Approvals
        .route("/api/admin/users", get(routes::users::list_users))
        .route(
            "/api/admin/users/{id}/approval",
            patch(routes::users::update_user_approval),
        )
        // Topics & Background Generation
        .route(
            "/api/topics",
            get(routes::topics::list_topics)
                .post(routes::topics::create_topic)
                .layer(DefaultBodyLimit::max(20 * 1024 * 1024)),
        )
        .route(
            "/api/topics/{id}",
            get(routes::topics::get_topic).delete(routes::topics::delete_topic),
        )
        .route("/api/topics/{id}/json", get(routes::topics::get_topic_json))
        .route(
            "/api/topics/{id}/units/{unit_id}/retry",
            post(routes::topics::retry_unit),
        )
        .route(
            "/api/topics/{id}/levels/{level_id}/generate-image",
            post(routes::topics::generate_level_image),
        )
        .route(
            "/api/topics/{id}/tags",
            put(routes::topics::update_topic_tags),
        )
        .route(
            "/api/topics/{id}/publish",
            post(routes::topics::publish_topic),
        )
        .route(
            "/api/topics/{id}/improve/suggest",
            post(routes::topics::suggest_topic_edit),
        )
        .route(
            "/api/topics/{id}/improve/apply",
            post(routes::topics::apply_topic_edit),
        )
        // Public Library
        .route("/api/library", get(routes::library::list_public_library))
        .route(
            "/api/library/{id}/enroll",
            post(routes::library::enroll_public_topic),
        )
        // Gameplay & Spaced Repetition
        .route(
            "/api/topics/{id}/ask",
            post(routes::tutor::ask_tutor),
        )
        .route(
            "/api/topics/{id}/levels/{level_id}/submit",
            post(routes::gameplay::submit_level),
        )
        .route(
            "/api/topics/{id}/mistakes",
            get(routes::gameplay::list_topic_mistakes),
        )
        .route(
            "/api/mistakes/due",
            get(routes::gameplay::list_all_due_mistakes),
        )
        .route(
            "/api/mistakes/{id}/review",
            post(routes::gameplay::review_mistake),
        )
        .route(
            "/api/me/refill-hearts",
            post(routes::gameplay::refill_hearts),
        )
        // Sharing
        .route(
            "/api/topics/{id}/shares",
            get(routes::shares::get_topic_shares).post(routes::shares::create_direct_share),
        )
        .route(
            "/api/topics/{id}/shares/{share_id}",
            delete(routes::shares::revoke_direct_share),
        )
        .route(
            "/api/topics/{id}/share-link",
            post(routes::shares::toggle_share_link),
        )
        .route("/api/shares/pending", get(routes::shares::list_pending_invites))
        .route(
            "/api/shares/{share_id}/accept",
            post(routes::shares::accept_direct_share),
        )
        .route("/api/share/{code}", get(routes::shares::preview_share_code))
        .route(
            "/api/share/{code}/enroll",
            post(routes::shares::enroll_via_share_code),
        )
        // Cached Level Images (Local Disk + Private R2 Proxy)
        .nest_service("/api/assets/levels", ServeDir::new(images_dir))
        .route("/api/assets/r2/{*key}", get(proxy_r2_asset))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("BrainSprout backend listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP port");
    axum::serve(listener, app).await.expect("Server error");
}

async fn proxy_r2_asset(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<Response<Body>, AppError> {
    let (bytes, content_type) = get_r2_object(&state, &key).await?;
    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
        .body(Body::from(bytes))
        .unwrap())
}

async fn seed_initial_admin(pool: &sqlx::PgPool, config: &AppConfig) -> Result<(), AppError> {
    let (Some(username_raw), Some(password)) = (&config.admin_username, &config.admin_password)
    else {
        return Ok(());
    };

    let admin_exists: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE is_admin = TRUE")
        .fetch_one(pool)
        .await?;

    if admin_exists.0 > 0 {
        return Ok(());
    }

    let username = username_raw.trim().to_lowercase();
    let email = config
        .admin_email
        .as_deref()
        .unwrap_or("admin@brainsprout.local")
        .trim()
        .to_lowercase();

    // If a user with that username already exists, promote them; otherwise insert new admin.
    let existing: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM users WHERE username = $1 OR email = $2 LIMIT 1")
            .bind(&username)
            .bind(&email)
            .fetch_optional(pool)
            .await?;

    if let Some((uid,)) = existing {
        sqlx::query("UPDATE users SET is_admin = TRUE, ai_approved = TRUE WHERE id = $1")
            .bind(uid)
            .execute(pool)
            .await?;
        tracing::info!("Promoted existing user '{username}' to initial admin");
    } else {
        let pw_hash = hash_password(password)?;
        sqlx::query(
            r#"
            INSERT INTO users (id, username, email, display_name, password_hash, is_admin, ai_approved)
            VALUES ($1, $2, $3, $4, $5, TRUE, TRUE)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&username)
        .bind(&email)
        .bind(&config.admin_display_name)
        .bind(&pw_hash)
        .execute(pool)
        .await?;
        tracing::info!("Seeded initial admin account '{username}' from environment variables");
    }

    Ok(())
}
