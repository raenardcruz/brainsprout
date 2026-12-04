use std::net::SocketAddr;

use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Path, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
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

use brainsprout_backend::{
    config::AppConfig,
    crypto::hash_password,
    error::AppError,
    routes,
    services::{generator::recover_interrupted_jobs, storage::get_r2_object_range},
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
    tokio::fs::create_dir_all(std::path::PathBuf::from(&config.storage_dir).join("media"))
        .await
        .expect("Failed to create STORAGE_DIR/media");
    tokio::fs::create_dir_all(std::path::PathBuf::from(&config.storage_dir).join("models"))
        .await
        .expect("Failed to create STORAGE_DIR/models");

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
        .route("/api/auth/invites/{code}", get(routes::auth::preview_invite))
        .route("/api/auth/login", post(routes::auth::login))
        .route("/api/auth/logout", post(routes::auth::logout))
        .route("/api/auth/me", get(routes::auth::me))
        .route(
            "/api/auth/switch-account",
            post(routes::auth::switch_account),
        )
        .route(
            "/api/auth/join-invite",
            post(routes::auth::join_invite_authenticated),
        )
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
        // Admin User Approvals & Accounts Management
        .route("/api/admin/users", get(routes::users::list_users))
        .route(
            "/api/admin/users/{id}/approval",
            patch(routes::users::update_user_approval),
        )
        .route(
            "/api/admin/accounts",
            get(routes::accounts::admin_list_accounts),
        )
        .route(
            "/api/admin/accounts/{id}",
            patch(routes::accounts::admin_update_account)
                .delete(routes::accounts::admin_delete_account),
        )
        .route(
            "/api/admin/accounts/{id}/members",
            get(routes::accounts::admin_list_account_members),
        )
        // Account Admin & Educator Routes
        .route("/api/account", get(routes::accounts::get_my_account))
        .route(
            "/api/account/settings",
            patch(routes::accounts::update_my_account_settings),
        )
        .route(
            "/api/account/members",
            get(routes::accounts::list_account_members)
                .post(routes::accounts::create_account_member),
        )
        .route(
            "/api/account/members/{id}",
            patch(routes::accounts::update_account_member),
        )
        .route(
            "/api/account/invites",
            get(routes::accounts::list_account_invites)
                .post(routes::accounts::create_account_invite),
        )
        .route(
            "/api/account/invites/{id}",
            delete(routes::accounts::delete_account_invite),
        )
        .route(
            "/api/account/links",
            get(routes::accounts::list_parent_student_links)
                .post(routes::accounts::create_parent_student_link),
        )
        .route(
            "/api/account/links/{id}",
            delete(routes::accounts::delete_parent_student_link),
        )
        .route(
            "/api/account/students",
            get(routes::accounts::list_accessible_students),
        )
        // Topics & Background Generation + Manual Visual Studio
        .route(
            "/api/topics",
            get(routes::topics::list_topics)
                .post(routes::topics::create_topic)
                .layer(DefaultBodyLimit::max(20 * 1024 * 1024)),
        )
        .route(
            "/api/topics/jobs",
            post(routes::topics::create_topic_job)
                .layer(DefaultBodyLimit::max(20 * 1024 * 1024)),
        )
        .route(
            "/api/topics/jobs/{job_id}",
            get(routes::topics::get_topic_job),
        )
        .route(
            "/api/topics/manual",
            post(routes::studio::create_manual_topic),
        )
        .route(
            "/api/topics/import-json",
            post(routes::studio::import_topic_json)
                .layer(DefaultBodyLimit::max(20 * 1024 * 1024)),
        )
        .route(
            "/api/topics/{id}",
            get(routes::topics::get_topic)
                .patch(routes::studio::update_topic_metadata)
                .delete(routes::topics::delete_topic),
        )
        .route("/api/topics/{id}/json", get(routes::topics::get_topic_json))
        .route(
            "/api/topics/{id}/units",
            post(routes::studio::create_unit),
        )
        .route(
            "/api/topics/{id}/units/reorder",
            post(routes::studio::reorder_units),
        )
        .route(
            "/api/topics/{id}/units/{unit_id}",
            patch(routes::studio::update_unit).delete(routes::studio::delete_unit),
        )
        .route(
            "/api/topics/{id}/units/{unit_id}/levels",
            post(routes::studio::create_level),
        )
        .route(
            "/api/topics/{id}/units/{unit_id}/levels/reorder",
            post(routes::studio::reorder_levels),
        )
        .route(
            "/api/topics/{id}/levels/{level_id}",
            put(routes::studio::update_level).delete(routes::studio::delete_level),
        )
        // Media Upload & Streaming
        .route(
            "/api/media",
            get(routes::media::list_my_media),
        )
        .route(
            "/api/media/upload",
            post(routes::media::upload_media)
                .layer(DefaultBodyLimit::max(110 * 1024 * 1024)),
        )
        .route(
            "/api/media/{id}",
            delete(routes::media::delete_media),
        )
        // 3D Archipelago, Islands, Fog of Forgetting, Decor & Custom Models
        .route(
            "/api/archipelago/state",
            get(routes::islands::get_archipelago_state),
        )
        .route(
            "/api/topics/{id}/units/{unit_id}/upgrade",
            post(routes::islands::upgrade_unit_building),
        )
        .route(
            "/api/topics/{id}/units/{unit_id}/position",
            patch(routes::islands::update_unit_position),
        )
        .route(
            "/api/topics/{id}/units/{unit_id}/review",
            get(routes::islands::get_unit_review),
        )
        .route(
            "/api/topics/{id}/units/{unit_id}/review/submit",
            post(routes::islands::submit_unit_review),
        )
        .route(
            "/api/topics/{id}/units/{unit_id}/clear-fog-shield",
            post(routes::islands::clear_fog_with_shield),
        )
        .route(
            "/api/topics/{id}/units/{unit_id}/simulate-fog",
            post(routes::islands::simulate_fog),
        )
        .route(
            "/api/topics/{id}/structures",
            post(routes::islands::create_island_structure),
        )
        .route(
            "/api/structures/{structure_id}/position",
            patch(routes::islands::update_structure_position),
        )
        .route(
            "/api/structures/{structure_id}",
            delete(routes::islands::delete_island_structure),
        )
        .route(
            "/api/topics/{id}/decor",
            post(routes::islands::add_island_decor),
        )
        .route(
            "/api/decor/{decor_id}",
            patch(routes::islands::update_island_decor)
                .delete(routes::islands::delete_island_decor),
        )
        .route(
            "/api/structures/catalog",
            get(routes::islands::get_structure_catalog),
        )
        .route(
            "/api/admin/models-3d",
            get(routes::islands::list_custom_3d_models)
                .post(routes::islands::upload_custom_3d_model)
                .layer(DefaultBodyLimit::max(25 * 1024 * 1024)),
        )
        .route(
            "/api/admin/models-3d/{model_id}",
            put(routes::islands::update_custom_3d_model)
                .delete(routes::islands::delete_custom_3d_model),
        )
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
        .route(
            "/api/insights/copilot",
            get(routes::gameplay::get_copilot_insights),
        )
        // Sharing & Lesson Assignment
        .route(
            "/api/topics/{id}/assign",
            post(routes::shares::assign_topic_to_students),
        )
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
        // Cached Level Images, Uploaded Media (with Range streaming), Models & Private R2 Proxy
        .nest_service("/api/assets/levels", ServeDir::new(images_dir))
        .route("/api/assets/media/{*path}", get(routes::media::serve_local_media))
        .route("/api/assets/models/{file_name}", get(routes::islands::serve_local_model))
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
    headers: HeaderMap,
) -> Result<Response<Body>, AppError> {
    let range_hdr = headers.get(header::RANGE).and_then(|v| v.to_str().ok());
    let (status_code, bytes, content_type, content_range) =
        get_r2_object_range(&state, &key, range_hdr).await?;
    let mut builder = Response::builder()
        .status(StatusCode::from_u16(status_code).unwrap_or(StatusCode::OK))
        .header(header::CONTENT_TYPE, content_type)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable");
    if let Some(cr) = content_range {
        builder = builder.header(header::CONTENT_RANGE, cr);
    }
    Ok(builder.body(Body::from(bytes)).unwrap())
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
        let default_account_id = Uuid::parse_str("00000000-0000-0000-0000-000000000001")
            .expect("valid default account uuid");
        sqlx::query(
            r#"
            INSERT INTO accounts (id, name, ai_enabled, invites_enabled, allowed_game_mode, student_library_access)
            VALUES ($1, 'Default Account', TRUE, TRUE, 'both', 'account_and_public')
            ON CONFLICT (id) DO NOTHING
            "#,
        )
        .bind(default_account_id)
        .execute(pool)
        .await?;

        let admin_id = Uuid::new_v4();
        sqlx::query(
            r#"
            INSERT INTO users (id, account_id, role, username, email, display_name, password_hash, is_admin, ai_approved)
            VALUES ($1, $2, 'admin', $3, $4, $5, $6, TRUE, TRUE)
            "#,
        )
        .bind(admin_id)
        .bind(default_account_id)
        .bind(&username)
        .bind(&email)
        .bind(&config.admin_display_name)
        .bind(&pw_hash)
        .execute(pool)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO account_memberships (id, user_id, account_id, role, ai_approved)
            VALUES ($1, $2, $3, 'admin', TRUE)
            ON CONFLICT (user_id, account_id) DO NOTHING
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(admin_id)
        .bind(default_account_id)
        .execute(pool)
        .await?;
        tracing::info!("Seeded initial admin account '{username}' from environment variables");
    }

    Ok(())
}
