use std::{
    collections::{HashMap, VecDeque},
    time::{Duration, Instant},
};

use tokio::sync::Mutex;
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AiActionKind {
    TopicGeneration,
    TutorChat,
    TopicImprovement,
    ImageGeneration,
    UnitReview,
}

impl AiActionKind {
    fn label(self) -> &'static str {
        match self {
            AiActionKind::TopicGeneration => "course generation",
            AiActionKind::TutorChat => "Sprout AI tutor",
            AiActionKind::TopicImprovement => "topic improvement",
            AiActionKind::ImageGeneration => "image generation",
            AiActionKind::UnitReview => "AI review quiz generation",
        }
    }

    fn policy(self, is_admin: bool) -> (usize, Duration) {
        match (self, is_admin) {
            (AiActionKind::TopicGeneration, false) => (5, Duration::from_secs(10 * 60)),
            (AiActionKind::TopicGeneration, true) => (20, Duration::from_secs(10 * 60)),
            (AiActionKind::TutorChat, false) => (30, Duration::from_secs(5 * 60)),
            (AiActionKind::TutorChat, true) => (120, Duration::from_secs(5 * 60)),
            (AiActionKind::TopicImprovement, false) => (10, Duration::from_secs(10 * 60)),
            (AiActionKind::TopicImprovement, true) => (40, Duration::from_secs(10 * 60)),
            (AiActionKind::ImageGeneration, false) => (15, Duration::from_secs(10 * 60)),
            (AiActionKind::ImageGeneration, true) => (60, Duration::from_secs(10 * 60)),
            (AiActionKind::UnitReview, false) => (15, Duration::from_secs(10 * 60)),
            (AiActionKind::UnitReview, true) => (60, Duration::from_secs(10 * 60)),
        }
    }
}

pub struct AiRateLimiter {
    buckets: Mutex<HashMap<(Uuid, AiActionKind), VecDeque<Instant>>>,
}

impl Default for AiRateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl AiRateLimiter {
    pub fn new() -> Self {
        Self {
            buckets: Mutex::new(HashMap::new()),
        }
    }

    pub async fn check_and_record(
        &self,
        user_id: Uuid,
        is_admin: bool,
        kind: AiActionKind,
    ) -> Result<(), AppError> {
        self.check_and_record_at(user_id, is_admin, kind, Instant::now())
            .await
    }

    async fn check_and_record_at(
        &self,
        user_id: Uuid,
        is_admin: bool,
        kind: AiActionKind,
        now: Instant,
    ) -> Result<(), AppError> {
        let (max_requests, window) = kind.policy(is_admin);
        let mut guard = self.buckets.lock().await;
        let queue = guard.entry((user_id, kind)).or_default();

        while let Some(&oldest) = queue.front() {
            if now.saturating_duration_since(oldest) >= window {
                queue.pop_front();
            } else {
                break;
            }
        }

        if queue.len() >= max_requests {
            let retry_secs = queue
                .front()
                .map(|&oldest| {
                    let elapsed = now.saturating_duration_since(oldest);
                    window.saturating_sub(elapsed).as_secs().max(1)
                })
                .unwrap_or(60);

            return Err(AppError::TooManyRequests(format!(
                "Rate limit reached for {} ({} requests per {} minutes). Try again in {}s.",
                kind.label(),
                max_requests,
                window.as_secs() / 60,
                retry_secs
            )));
        }

        queue.push_back(now);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn enforces_sliding_window_and_per_user_isolation() {
        let limiter = AiRateLimiter::new();
        let u1 = Uuid::new_v4();
        let u2 = Uuid::new_v4();
        let t0 = Instant::now();

        for i in 0..5 {
            limiter
                .check_and_record_at(
                    u1,
                    false,
                    AiActionKind::TopicGeneration,
                    t0 + Duration::from_secs(i),
                )
                .await
                .expect("within limit");
        }

        let blocked = limiter
            .check_and_record_at(
                u1,
                false,
                AiActionKind::TopicGeneration,
                t0 + Duration::from_secs(10),
            )
            .await;
        assert!(matches!(blocked, Err(AppError::TooManyRequests(_))));

        // Different user is unaffected
        limiter
            .check_and_record_at(
                u2,
                false,
                AiActionKind::TopicGeneration,
                t0 + Duration::from_secs(10),
            )
            .await
            .expect("other user has independent bucket");

        // After 10-minute window passes, u1 can make requests again
        limiter
            .check_and_record_at(
                u1,
                false,
                AiActionKind::TopicGeneration,
                t0 + Duration::from_secs(10 * 60 + 1),
            )
            .await
            .expect("window expired");
    }

    #[tokio::test]
    async fn admins_get_higher_quotas() {
        let limiter = AiRateLimiter::new();
        let admin = Uuid::new_v4();
        let t0 = Instant::now();

        for i in 0..20 {
            limiter
                .check_and_record_at(
                    admin,
                    true,
                    AiActionKind::TopicGeneration,
                    t0 + Duration::from_secs(i),
                )
                .await
                .expect("admin within higher quota");
        }

        let blocked = limiter
            .check_and_record_at(
                admin,
                true,
                AiActionKind::TopicGeneration,
                t0 + Duration::from_secs(21),
            )
            .await;
        assert!(matches!(blocked, Err(AppError::TooManyRequests(_))));
    }
}
