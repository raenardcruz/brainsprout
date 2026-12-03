use std::sync::Arc;

use sqlx::PgPool;
use tokio::sync::Semaphore;

use crate::{
    config::AppConfig,
    services::{ai_rate_limit::AiRateLimiter, generation_jobs::GenerationJobStore},
};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
    pub http: reqwest::Client,
    pub gen_semaphore: Arc<Semaphore>,
    pub ai_rate_limiter: Arc<AiRateLimiter>,
    pub gen_jobs: Arc<GenerationJobStore>,
}

impl AppState {
    pub fn new(pool: PgPool, config: AppConfig) -> Self {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(120))
            .build()
            .expect("failed to build reqwest client");

        Self {
            pool,
            config,
            http,
            gen_semaphore: Arc::new(Semaphore::new(2)),
            ai_rate_limiter: Arc::new(AiRateLimiter::new()),
            gen_jobs: Arc::new(GenerationJobStore::new()),
        }
    }
}
