use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use serde::Serialize;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::{error::AppError, services::ai_pipeline::QualityReport};

const JOB_TTL: Duration = Duration::from_secs(30 * 60);

#[derive(Debug, Clone, Serialize)]
pub struct GenerationStepState {
    pub key: String,
    pub label: String,
    /// "pending" | "in_progress" | "done" | "warning" | "failed"
    pub status: String,
    pub detail: String,
    pub elapsed_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GenerationJobSnapshot {
    pub job_id: Uuid,
    /// "running" | "completed" | "failed"
    pub status: String,
    pub progress_percent: u8,
    pub current_step: String,
    pub steps: Vec<GenerationStepState>,
    pub quality_report: Option<QualityReport>,
    pub topic_id: Option<Uuid>,
    pub error: Option<String>,
}

struct StoredJob {
    user_id: Uuid,
    created_at: Instant,
    step_started_at: Option<(String, Instant)>,
    snapshot: GenerationJobSnapshot,
}

fn default_steps() -> Vec<GenerationStepState> {
    vec![
        GenerationStepState {
            key: "guard".to_string(),
            label: "Guard".to_string(),
            status: "pending".to_string(),
            detail: "Checking topic relevance, safety & documents".to_string(),
            elapsed_ms: None,
        },
        GenerationStepState {
            key: "learn".to_string(),
            label: "Learn".to_string(),
            status: "pending".to_string(),
            detail: "Generating course roadmap & Unit 1 lessons".to_string(),
            elapsed_ms: None,
        },
        GenerationStepState {
            key: "review".to_string(),
            label: "Review".to_string(),
            status: "pending".to_string(),
            detail: "Auditing accuracy, grounding & exercise structure".to_string(),
            elapsed_ms: None,
        },
        GenerationStepState {
            key: "score".to_string(),
            label: "Score".to_string(),
            status: "pending".to_string(),
            detail: "Scoring quality rubric & verifying pass threshold".to_string(),
            elapsed_ms: None,
        },
        GenerationStepState {
            key: "save".to_string(),
            label: "Finalize".to_string(),
            status: "pending".to_string(),
            detail: "Saving quest path, 3D island & queueing Units 2+".to_string(),
            elapsed_ms: None,
        },
    ]
}

fn compute_progress(steps: &[GenerationStepState], job_status: &str) -> u8 {
    if job_status == "completed" {
        return 100;
    }
    let total = steps.len().max(1) as f32;
    let mut units = 0.0f32;
    for s in steps {
        match s.status.as_str() {
            "done" | "warning" => units += 1.0,
            "in_progress" => units += 0.45,
            _ => {}
        }
    }
    ((units / total) * 100.0).round().clamp(5.0, 99.0) as u8
}

pub struct GenerationJobStore {
    jobs: Mutex<HashMap<Uuid, StoredJob>>,
}

impl Default for GenerationJobStore {
    fn default() -> Self {
        Self::new()
    }
}

impl GenerationJobStore {
    pub fn new() -> Self {
        Self {
            jobs: Mutex::new(HashMap::new()),
        }
    }

    pub async fn create_job(&self, user_id: Uuid) -> GenerationJobSnapshot {
        let mut guard = self.jobs.lock().await;
        let now = Instant::now();
        guard.retain(|_, j| now.saturating_duration_since(j.created_at) < JOB_TTL);

        let job_id = Uuid::new_v4();
        let mut steps = default_steps();
        steps[0].status = "in_progress".to_string();

        let snapshot = GenerationJobSnapshot {
            job_id,
            status: "running".to_string(),
            progress_percent: compute_progress(&steps, "running"),
            current_step: "guard".to_string(),
            steps,
            quality_report: None,
            topic_id: None,
            error: None,
        };

        guard.insert(
            job_id,
            StoredJob {
                user_id,
                created_at: now,
                step_started_at: Some(("guard".to_string(), now)),
                snapshot: snapshot.clone(),
            },
        );

        snapshot
    }

    pub async fn start_step(&self, job_id: Uuid, key: &str, detail: &str) {
        let mut guard = self.jobs.lock().await;
        let Some(job) = guard.get_mut(&job_id) else {
            return;
        };
        if let Some(step) = job.snapshot.steps.iter_mut().find(|s| s.key == key) {
            step.status = "in_progress".to_string();
            if !detail.is_empty() {
                step.detail = detail.to_string();
            }
        }
        job.snapshot.current_step = key.to_string();
        job.step_started_at = Some((key.to_string(), Instant::now()));
        job.snapshot.progress_percent =
            compute_progress(&job.snapshot.steps, &job.snapshot.status);
    }

    pub async fn update_step_detail(&self, job_id: Uuid, key: &str, detail: &str) {
        let mut guard = self.jobs.lock().await;
        let Some(job) = guard.get_mut(&job_id) else {
            return;
        };
        if let Some(step) = job.snapshot.steps.iter_mut().find(|s| s.key == key) {
            step.detail = detail.to_string();
        }
    }

    pub async fn complete_step(&self, job_id: Uuid, key: &str, detail: &str, warning: bool) {
        let mut guard = self.jobs.lock().await;
        let Some(job) = guard.get_mut(&job_id) else {
            return;
        };
        let elapsed_ms = job
            .step_started_at
            .as_ref()
            .filter(|(k, _)| k == key)
            .map(|(_, started)| Instant::now().saturating_duration_since(*started).as_millis() as u64);

        if let Some(step) = job.snapshot.steps.iter_mut().find(|s| s.key == key) {
            step.status = if warning {
                "warning".to_string()
            } else {
                "done".to_string()
            };
            if !detail.is_empty() {
                step.detail = detail.to_string();
            }
            step.elapsed_ms = elapsed_ms;
        }
        job.snapshot.progress_percent =
            compute_progress(&job.snapshot.steps, &job.snapshot.status);
    }

    pub async fn set_quality_report(&self, job_id: Uuid, report: QualityReport) {
        let mut guard = self.jobs.lock().await;
        if let Some(job) = guard.get_mut(&job_id) {
            job.snapshot.quality_report = Some(report);
        }
    }

    pub async fn complete_job(&self, job_id: Uuid, topic_id: Uuid) {
        let mut guard = self.jobs.lock().await;
        let Some(job) = guard.get_mut(&job_id) else {
            return;
        };
        job.snapshot.status = "completed".to_string();
        job.snapshot.topic_id = Some(topic_id);
        job.snapshot.progress_percent = 100;
    }

    pub async fn fail_job(&self, job_id: Uuid, step_key: &str, error: &str) {
        let mut guard = self.jobs.lock().await;
        let Some(job) = guard.get_mut(&job_id) else {
            return;
        };
        let elapsed_ms = job
            .step_started_at
            .as_ref()
            .filter(|(k, _)| k == step_key)
            .map(|(_, started)| Instant::now().saturating_duration_since(*started).as_millis() as u64);

        if let Some(step) = job.snapshot.steps.iter_mut().find(|s| s.key == step_key) {
            step.status = "failed".to_string();
            step.detail = error.to_string();
            step.elapsed_ms = elapsed_ms;
        }
        job.snapshot.status = "failed".to_string();
        job.snapshot.current_step = step_key.to_string();
        job.snapshot.error = Some(error.to_string());
    }

    pub async fn get_snapshot(
        &self,
        job_id: Uuid,
        requester_id: Uuid,
        is_admin: bool,
    ) -> Result<GenerationJobSnapshot, AppError> {
        let guard = self.jobs.lock().await;
        let job = guard
            .get(&job_id)
            .ok_or_else(|| AppError::NotFound("Generation job not found or expired".to_string()))?;

        if job.user_id != requester_id && !is_admin {
            return Err(AppError::Forbidden(
                "You do not have permission to view this generation job".to_string(),
            ));
        }

        Ok(job.snapshot.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn tracks_step_transitions_and_ownership() {
        let store = GenerationJobStore::new();
        let owner = Uuid::new_v4();
        let other = Uuid::new_v4();

        let init = store.create_job(owner).await;
        assert_eq!(init.status, "running");
        assert_eq!(init.current_step, "guard");
        assert_eq!(init.steps[0].status, "in_progress");

        // Other non-admin user cannot view
        let denied = store.get_snapshot(init.job_id, other, false).await;
        assert!(matches!(denied, Err(AppError::Forbidden(_))));

        // Admin can view
        assert!(store.get_snapshot(init.job_id, other, true).await.is_ok());

        store
            .complete_step(init.job_id, "guard", "Topic verified", false)
            .await;
        store
            .start_step(init.job_id, "learn", "Building Unit 1")
            .await;
        let mid = store.get_snapshot(init.job_id, owner, false).await.unwrap();
        assert_eq!(mid.steps[0].status, "done");
        assert_eq!(mid.steps[1].status, "in_progress");
        assert!(mid.progress_percent >= 25 && mid.progress_percent < 100);

        let tid = Uuid::new_v4();
        store.complete_job(init.job_id, tid).await;
        let done = store.get_snapshot(init.job_id, owner, false).await.unwrap();
        assert_eq!(done.status, "completed");
        assert_eq!(done.progress_percent, 100);
        assert_eq!(done.topic_id, Some(tid));
    }

    #[tokio::test]
    async fn records_step_failure() {
        let store = GenerationJobStore::new();
        let owner = Uuid::new_v4();
        let init = store.create_job(owner).await;

        store
            .fail_job(init.job_id, "guard", "Off-topic prompt blocked")
            .await;
        let snap = store.get_snapshot(init.job_id, owner, false).await.unwrap();
        assert_eq!(snap.status, "failed");
        assert_eq!(snap.steps[0].status, "failed");
        assert_eq!(snap.error.as_deref(), Some("Off-topic prompt blocked"));
    }
}
