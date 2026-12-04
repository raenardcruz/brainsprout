use rand::{distributions::Alphanumeric, Rng};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{
        curriculum::{
            enforce_image_budget, normalize_level_content, GeneratedLevelSpec, LevelContentJson,
            Stage1CourseResponse, Stage2UnitResponse, UnitOutline,
        },
        topic::{CreateTopicRequest, LevelRow, TopicDocumentRow, TopicRow, UnitRow},
    },
    services::{
        ai_pipeline::{
            guard_topic_input, repair_unit_levels, review_and_score_unit, QualityReport,
        },
        documents::{
            prepared_docs_to_gemini_parts, stored_docs_to_gemini_parts,
            validate_and_prepare_documents,
        },
        gemini::{
            generate_image, generate_json_with_documents, resolve_runtime_ai_config,
            RuntimeAiConfig,
        },
        island_layout::{
            default_building_for_unit, default_level_difficulty, ensure_user_island_initialized,
            normalize_biome, pick_biome_for_topic_seed,
        },
        prompts::{
            normalize_activity_mode, normalize_age_band, pedagogical_system_prompt_for,
            stage1_user_prompt, stage2_unit_prompt, Stage1PromptParams, Stage2PromptParams,
        },
        storage::save_level_image,
    },
    state::AppState,
};

fn generate_share_code() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(10)
        .map(char::from)
        .collect::<String>()
        .to_uppercase()
}

pub fn normalize_tags(raw_tags: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for raw in raw_tags {
        let collapsed: String = raw
            .trim()
            .trim_start_matches('#')
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if collapsed.is_empty() || collapsed.chars().count() > 32 {
            continue;
        }
        if !out.contains(&collapsed) {
            out.push(collapsed);
        }
        if out.len() >= 8 {
            break;
        }
    }
    out
}

pub async fn sync_topic_tags_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    topic_id: Uuid,
    raw_tags: &[String],
) -> Result<Vec<String>, AppError> {
    let normalized = normalize_tags(raw_tags);
    sqlx::query("DELETE FROM topic_tags WHERE topic_id = $1")
        .bind(topic_id)
        .execute(&mut **tx)
        .await?;

    for tag_name in &normalized {
        let tag_row: (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tags (id, name)
            VALUES ($1, $2)
            ON CONFLICT (name) DO UPDATE SET name = EXCLUDED.name
            RETURNING id
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(tag_name)
        .fetch_one(&mut **tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO topic_tags (topic_id, tag_id)
            VALUES ($1, $2)
            ON CONFLICT (topic_id, tag_id) DO NOTHING
            "#,
        )
        .bind(topic_id)
        .bind(tag_row.0)
        .execute(&mut **tx)
        .await?;
    }

    Ok(normalized)
}

pub async fn create_topic_and_start_background(
    state: &AppState,
    user_id: Uuid,
    req: CreateTopicRequest,
) -> Result<TopicRow, AppError> {
    create_topic_with_progress(state, user_id, req, None).await
}

async fn fail_if_job(state: &AppState, job_id: Option<Uuid>, step_key: &str, err: &AppError) {
    if let Some(jid) = job_id {
        state
            .gen_jobs
            .fail_job(jid, step_key, &err.to_string())
            .await;
    }
}

pub async fn create_topic_with_progress(
    state: &AppState,
    user_id: Uuid,
    req: CreateTopicRequest,
    job_id: Option<Uuid>,
) -> Result<TopicRow, AppError> {
    if let Some(jid) = job_id {
        state
            .gen_jobs
            .start_step(jid, "guard", "Validating files & checking topic relevance...")
            .await;
    }

    let prepared_docs = match validate_and_prepare_documents(&req.documents) {
        Ok(docs) => docs,
        Err(e) => {
            fail_if_job(state, job_id, "guard", &e).await;
            return Err(e);
        }
    };
    let raw_prompt = req.prompt.trim();

    if prepared_docs.is_empty() && raw_prompt.len() < 3 {
        let err = AppError::BadRequest(
            "Please enter what you want to learn (at least 3 characters) or upload a source file."
                .to_string(),
        );
        fail_if_job(state, job_id, "guard", &err).await;
        return Err(err);
    }

    let prompt_clean: String = if raw_prompt.is_empty() {
        let names = prepared_docs
            .iter()
            .map(|d| d.filename.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        format!("Study uploaded document(s): {names}")
            .chars()
            .take(240)
            .collect()
    } else {
        raw_prompt.to_string()
    };

    let difficulty = req
        .difficulty
        .unwrap_or_else(|| "beginner".to_string())
        .to_lowercase();
    let learning_goal = req
        .learning_goal
        .unwrap_or_else(|| "Practical mastery and long-term recall".to_string());
    let units_count = req.units_count.unwrap_or(3).clamp(2, 5);
    let activity_mode = normalize_activity_mode(req.activity_mode.as_deref());
    let age_band: &'static str = match req.age_band.as_deref() {
        Some(raw) if !raw.trim().is_empty() => normalize_age_band(Some(raw)),
        _ => {
            let user_band: Option<(String,)> =
                sqlx::query_as("SELECT learner_age_band FROM users WHERE id = $1")
                    .bind(user_id)
                    .fetch_optional(&state.pool)
                    .await
                    .unwrap_or(None);
            normalize_age_band(user_band.as_ref().map(|(b,)| b.as_str()))
        }
    };

    let ai = match resolve_runtime_ai_config(state).await {
        Ok(cfg) => cfg,
        Err(e) => {
            fail_if_job(state, job_id, "guard", &e).await;
            return Err(e);
        }
    };

    let doc_parts = prepared_docs_to_gemini_parts(&prepared_docs);
    let doc_names: Vec<String> = prepared_docs.iter().map(|d| d.filename.clone()).collect();

    // Step 1: GUARD
    let guard_verdict = match guard_topic_input(
        &state.http,
        &ai,
        &prompt_clean,
        &learning_goal,
        &doc_parts,
        &doc_names,
    )
    .await
    {
        Ok(v) => v,
        Err(e) => {
            fail_if_job(state, job_id, "guard", &e).await;
            return Err(e);
        }
    };

    if !guard_verdict.allowed {
        let err = AppError::BadRequest(format!(
            "Request blocked by Guard: {}",
            guard_verdict.reason
        ));
        fail_if_job(state, job_id, "guard", &err).await;
        return Err(err);
    }

    if let Some(jid) = job_id {
        let detail = if doc_names.is_empty() {
            "Verified educational topic & safe prompt".to_string()
        } else {
            format!(
                "Verified topic & {} grounded document(s)",
                doc_names.len()
            )
        };
        state.gen_jobs.complete_step(jid, "guard", &detail, false).await;
        state
            .gen_jobs
            .start_step(
                jid,
                "learn",
                &format!("Generating {units_count}-unit roadmap & Unit 1 lessons..."),
            )
            .await;
    }

    // Step 2: LEARN
    let sys_prompt =
        pedagogical_system_prompt_for(!prepared_docs.is_empty(), activity_mode, age_band);

    let stage1_prompt = stage1_user_prompt(Stage1PromptParams {
        topic_prompt: &prompt_clean,
        difficulty: &difficulty,
        age_band,
        learning_goal: &learning_goal,
        units_count,
        max_images_per_unit: ai.max_images_per_unit,
        activity_mode,
        document_names: &doc_names,
    });

    let mut stage1: Stage1CourseResponse = match generate_json_with_documents(
        &state.http,
        &ai.api_key,
        &ai.text_model_id,
        &sys_prompt,
        &doc_parts,
        &stage1_prompt,
    )
    .await
    {
        Ok(s) => s,
        Err(e) => {
            fail_if_job(state, job_id, "learn", &e).await;
            return Err(e);
        }
    };

    if stage1.units_outline.is_empty() || stage1.unit_1_levels.is_empty() {
        let err = AppError::ExternalApi(
            "AI returned an incomplete curriculum. Please try again.".to_string(),
        );
        fail_if_job(state, job_id, "learn", &err).await;
        return Err(err);
    }

    let max_imgs = if ai.image_generation_mode == "auto" {
        ai.max_images_per_unit.max(0) as usize
    } else {
        0
    };
    enforce_image_budget(&mut stage1.unit_1_levels, max_imgs);

    if let Some(jid) = job_id {
        state
            .gen_jobs
            .complete_step(
                jid,
                "learn",
                &format!(
                    "Drafted \"{}\" ({} units, {} Unit 1 levels)",
                    stage1.title,
                    stage1.units_outline.len(),
                    stage1.unit_1_levels.len()
                ),
                false,
            )
            .await;
        state
            .gen_jobs
            .start_step(
                jid,
                "review",
                "Auditing factual accuracy, document grounding & exercise validity...",
            )
            .await;
    }

    // Step 3: REVIEW & Step 4: SCORE
    let unit1_title = stage1
        .units_outline
        .first()
        .map(|u| u.title.as_str())
        .unwrap_or("Unit 1");

    let mut unit1_report: QualityReport = review_and_score_unit(
        &state.http,
        &ai,
        &stage1.title,
        &prompt_clean,
        unit1_title,
        &doc_parts,
        &doc_names,
        &stage1.unit_1_levels,
    )
    .await;

    if let Some(jid) = job_id {
        let issue_count = unit1_report.issues.len();
        let review_detail = if issue_count == 0 {
            "All concept cards & exercises passed audit".to_string()
        } else {
            format!("Audit flagged {issue_count} issue(s) to verify")
        };
        state
            .gen_jobs
            .complete_step(jid, "review", &review_detail, issue_count > 0)
            .await;
        state
            .gen_jobs
            .start_step(
                jid,
                "score",
                &format!("Initial score: {}/100 — checking threshold...", unit1_report.overall_score),
            )
            .await;
    }

    let mut score_warning = false;
    if !unit1_report.passed {
        score_warning = true;
        if let Some(jid) = job_id {
            state
                .gen_jobs
                .update_step_detail(
                    jid,
                    "score",
                    &format!(
                        "Score {}/100 below threshold — repairing flagged issues...",
                        unit1_report.overall_score
                    ),
                )
                .await;
        }
        if let Ok(mut repaired) = repair_unit_levels(
            &state.http,
            &ai,
            &stage1.title,
            &prompt_clean,
            unit1_title,
            &doc_parts,
            &doc_names,
            &stage1.unit_1_levels,
            &unit1_report.issues,
        )
        .await
        {
            enforce_image_budget(&mut repaired, max_imgs);
            stage1.unit_1_levels = repaired;
            let mut re_scored = review_and_score_unit(
                &state.http,
                &ai,
                &stage1.title,
                &prompt_clean,
                unit1_title,
                &doc_parts,
                &doc_names,
                &stage1.unit_1_levels,
            )
            .await;
            re_scored.retried = true;
            unit1_report = re_scored;
        }
    }

    if let Some(jid) = job_id {
        state
            .gen_jobs
            .set_quality_report(jid, unit1_report.clone())
            .await;
        let score_detail = if unit1_report.retried {
            format!(
                "Score {}/100 after auto-repair ({})",
                unit1_report.overall_score,
                if unit1_report.passed { "Passed" } else { "Saved with warnings" }
            )
        } else {
            format!("Quality score {}/100 — Passed", unit1_report.overall_score)
        };
        state
            .gen_jobs
            .complete_step(jid, "score", &score_detail, score_warning)
            .await;
        state
            .gen_jobs
            .start_step(jid, "save", "Saving quest path, 3D island & queueing Units 2+...")
            .await;
    }

    let unit1_report_json = serde_json::to_value(&unit1_report).ok();

    let topic_id = Uuid::new_v4();
    let share_code = generate_share_code();
    let has_more_units = stage1.units_outline.len() > 1;
    let initial_topic_status = if has_more_units { "generating" } else { "ready" };
    let is_public = req.is_public.unwrap_or(false);

    let mut combined_tags = req.tags.clone();
    if combined_tags.is_empty() {
        combined_tags = stage1.tags.clone();
    } else {
        for t in &stage1.tags {
            if combined_tags.len() >= 6 {
                break;
            }
            if !combined_tags.iter().any(|x| x.eq_ignore_ascii_case(t)) {
                combined_tags.push(t.clone());
            }
        }
    }

    let biome = match req.biome.as_deref().map(str::trim).filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("auto")) {
        Some(b) => normalize_biome(Some(b)),
        None => pick_biome_for_topic_seed(&stage1.title).to_string(),
    };

    let visibility = match req.visibility.as_deref() {
        Some("public") => "public",
        Some("account") => "account",
        Some("private") => "private",
        _ => {
            if is_public {
                "public"
            } else {
                "private"
            }
        }
    };
    let is_public = visibility == "public";

    let mut tx = match state.pool.begin().await {
        Ok(t) => t,
        Err(e) => {
            let err = AppError::from(e);
            fail_if_job(state, job_id, "save", &err).await;
            return Err(err);
        }
    };

    let topic: TopicRow = sqlx::query_as(
        r#"
        INSERT INTO topics (
            id, account_id, creator_id, title, prompt, description, difficulty,
            icon_emoji, accent_color, learning_goal, activity_mode, biome, age_band, source_type, generation_status,
            quality_score, quality_report,
            share_code, share_link_enabled, is_public, visibility, published_at
        )
        VALUES ($1, (SELECT account_id FROM users WHERE id = $2), $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'ai', $13, $14, $15, $16, FALSE, $17, $18, CASE WHEN $18 <> 'private' THEN NOW() ELSE NULL END)
        RETURNING *
        "#,
    )
    .bind(topic_id)
    .bind(user_id)
    .bind(&stage1.title)
    .bind(&prompt_clean)
    .bind(&stage1.description)
    .bind(&difficulty)
    .bind(&stage1.icon_emoji)
    .bind(&stage1.accent_color)
    .bind(&learning_goal)
    .bind(activity_mode)
    .bind(&biome)
    .bind(age_band)
    .bind(initial_topic_status)
    .bind(unit1_report.overall_score)
    .bind(&unit1_report_json)
    .bind(&share_code)
    .bind(is_public)
    .bind(visibility)
    .fetch_one(&mut *tx)
    .await?;

    sync_topic_tags_tx(&mut tx, topic_id, &combined_tags).await?;

    for doc in &prepared_docs {
        sqlx::query(
            r#"
            INSERT INTO topic_documents (
                id, topic_id, filename, mime_type, size_bytes, text_content, binary_base64
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(topic_id)
        .bind(&doc.filename)
        .bind(&doc.mime_type)
        .bind(doc.size_bytes)
        .bind(&doc.text_content)
        .bind(&doc.binary_base64)
        .execute(&mut *tx)
        .await?;
    }

    let themes = ["green", "blue", "purple", "gold", "coral"];
    let mut unit1_image_jobs: Vec<(Uuid, String)> = Vec::new();

    for (idx, unit_outline) in stage1.units_outline.iter().enumerate() {
        let unit_id = Uuid::new_v4();
        let order_index = (idx + 1) as i32;
        let is_unit_one = order_index == 1;
        let unit_status = if is_unit_one { "ready" } else { "pending" };
        let unit_stage = if is_unit_one { "ready" } else { "queued" };
        let unit_q_score = if is_unit_one {
            Some(unit1_report.overall_score)
        } else {
            None
        };
        let unit_q_report = if is_unit_one {
            unit1_report_json.clone()
        } else {
            None
        };
        let theme = if unit_outline.color_theme.trim().is_empty() {
            themes[idx % themes.len()].to_string()
        } else {
            unit_outline.color_theme.clone()
        };

        let objectives_json = serde_json::to_value(&unit_outline.learning_objectives)
            .unwrap_or_else(|_| json!([]));

        let building_type = default_building_for_unit(&biome, order_index);

        sqlx::query(
            r#"
            INSERT INTO units (
                id, topic_id, order_index, title, description,
                color_theme, building_type, learning_objectives, generation_status,
                generation_stage, quality_score, quality_report
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            "#,
        )
        .bind(unit_id)
        .bind(topic_id)
        .bind(order_index)
        .bind(&unit_outline.title)
        .bind(&unit_outline.description)
        .bind(&theme)
        .bind(building_type)
        .bind(objectives_json)
        .bind(unit_status)
        .bind(unit_stage)
        .bind(unit_q_score)
        .bind(unit_q_report)
        .execute(&mut *tx)
        .await?;

        if is_unit_one {
            for (l_idx, lvl) in stage1.unit_1_levels.iter_mut().enumerate() {
                let level_id = Uuid::new_v4();
                let lvl_order = (l_idx + 1) as i32;
                let lvl_type = normalize_level_type(&lvl.level_type);
                let lvl_diff = default_level_difficulty(lvl_order, lvl_type);
                let image_status = if lvl.needs_image { "pending" } else { "none" };
                normalize_level_content(&mut lvl.content);
                let content_val = serde_json::to_value(&lvl.content).unwrap_or_else(|_| json!({}));

                sqlx::query(
                    r#"
                    INSERT INTO levels (
                        id, unit_id, topic_id, order_index, title, subtitle,
                        level_type, difficulty, xp_reward, needs_image, image_prompt,
                        image_status, content_json
                    )
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
                    "#,
                )
                .bind(level_id)
                .bind(unit_id)
                .bind(topic_id)
                .bind(lvl_order)
                .bind(&lvl.title)
                .bind(&lvl.subtitle)
                .bind(lvl_type)
                .bind(lvl_diff)
                .bind(lvl.xp_reward.clamp(10, 60))
                .bind(lvl.needs_image)
                .bind(&lvl.image_prompt)
                .bind(image_status)
                .bind(content_val)
                .execute(&mut *tx)
                .await?;

                if lvl.needs_image {
                    if let Some(prompt) = &lvl.image_prompt {
                        unit1_image_jobs.push((level_id, prompt.clone()));
                    }
                }
            }
        } else {
            // Insert placeholder levels from outline so the full winding roadmap is visible immediately
            let stubs = if unit_outline.level_titles.is_empty() {
                default_level_stubs()
            } else {
                unit_outline.level_titles.clone()
            };

            for (l_idx, stub) in stubs.iter().enumerate() {
                let level_id = Uuid::new_v4();
                let lvl_order = (l_idx + 1) as i32;
                let lvl_type = normalize_level_type(&stub.level_type);
                let lvl_diff = default_level_difficulty(lvl_order, lvl_type);
                sqlx::query(
                    r#"
                    INSERT INTO levels (
                        id, unit_id, topic_id, order_index, title, subtitle,
                        level_type, difficulty, xp_reward, needs_image, image_status
                    )
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 20, FALSE, 'none')
                    "#,
                )
                .bind(level_id)
                .bind(unit_id)
                .bind(topic_id)
                .bind(lvl_order)
                .bind(&stub.title)
                .bind(&stub.subtitle)
                .bind(lvl_type)
                .bind(lvl_diff)
                .execute(&mut *tx)
                .await?;
            }
        }
    }

    // Enroll creator and initialize 3D island state
    sqlx::query(
        r#"
        INSERT INTO topic_enrollments (id, user_id, topic_id, role)
        VALUES ($1, $2, $3, 'owner')
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(topic_id)
    .execute(&mut *tx)
    .await?;

    ensure_user_island_initialized(&mut tx, user_id, topic_id, &biome).await?;

    tx.commit().await?;

    if let Some(jid) = job_id {
        state
            .gen_jobs
            .complete_step(jid, "save", "Course saved! Opening your learning path...", false)
            .await;
        state.gen_jobs.complete_job(jid, topic_id).await;
    }

    let state_bg = state.clone();
    let outline_clone = stage1.units_outline.clone();
    let unit1_takeaways = extract_takeaways_from_levels(&stage1.unit_1_levels);

    tokio::spawn(async move {
        run_background_generation(
            state_bg,
            topic_id,
            outline_clone,
            unit1_takeaways,
            unit1_image_jobs,
        )
        .await;
    });

    Ok(topic)
}

async fn run_background_generation(
    state: AppState,
    topic_id: Uuid,
    outlines: Vec<UnitOutline>,
    mut prior_takeaways: Vec<String>,
    unit1_image_jobs: Vec<(Uuid, String)>,
) {
    let _permit = match state.gen_semaphore.acquire().await {
        Ok(p) => p,
        Err(_) => return,
    };

    let ai = match resolve_runtime_ai_config(&state).await {
        Ok(cfg) => cfg,
        Err(e) => {
            tracing::error!("Background generation skipped (AI config error): {e}");
            return;
        }
    };

    // 1. Generate selective images for Unit 1
    if ai.image_generation_mode == "auto" {
        for (level_id, img_prompt) in unit1_image_jobs {
            if let Err(e) = process_level_image(&state, &ai, level_id, &img_prompt).await {
                tracing::warn!("Unit 1 image generation failed for {level_id}: {e}");
            }
        }
    }

    let topic: TopicRow = match sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await
    {
        Ok(Some(t)) => t,
        _ => return,
    };

    let units: Vec<UnitRow> =
        match sqlx::query_as("SELECT * FROM units WHERE topic_id = $1 ORDER BY order_index ASC")
            .bind(topic_id)
            .fetch_all(&state.pool)
            .await
        {
            Ok(u) => u,
            Err(_) => return,
        };

    // 2. Sequentially generate Units 2..N
    for unit in units.into_iter().filter(|u| u.order_index > 1) {
        let outline = outlines
            .iter()
            .find(|o| o.order_index == unit.order_index)
            .cloned();

        if let Err(e) = generate_single_unit(
            &state,
            &ai,
            &topic,
            &unit,
            outline.as_ref(),
            &mut prior_takeaways,
        )
        .await
        {
            tracing::error!(
                "Unit {} generation failed for topic {}: {}",
                unit.order_index,
                topic.id,
                e
            );
            let _ = sqlx::query(
                "UPDATE units SET generation_status = 'failed', generation_stage = 'failed', generation_error = $2 WHERE id = $1",
            )
            .bind(unit.id)
            .bind(e.to_string())
            .execute(&state.pool)
            .await;
        }
    }

    refresh_topic_generation_status(&state.pool, topic_id).await;
}

pub async fn retry_unit_generation(
    state: &AppState,
    topic_id: Uuid,
    unit_id: Uuid,
) -> Result<(), AppError> {
    let topic: TopicRow = sqlx::query_as("SELECT * FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    let unit: UnitRow = sqlx::query_as("SELECT * FROM units WHERE id = $1 AND topic_id = $2")
        .bind(unit_id)
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Unit not found".to_string()))?;

    let ai = resolve_runtime_ai_config(state).await?;
    let mut prior_takeaways = load_prior_takeaways(&state.pool, topic_id, unit.order_index).await;

    sqlx::query("UPDATE units SET generation_status = 'generating', generation_stage = 'learn', generation_error = NULL WHERE id = $1")
        .bind(unit_id)
        .execute(&state.pool)
        .await?;

    let state_bg = state.clone();
    tokio::spawn(async move {
        let _permit = match state_bg.gen_semaphore.acquire().await {
            Ok(p) => p,
            Err(_) => return,
        };
        if let Err(e) =
            generate_single_unit(&state_bg, &ai, &topic, &unit, None, &mut prior_takeaways).await
        {
            let _ = sqlx::query(
                "UPDATE units SET generation_status = 'failed', generation_stage = 'failed', generation_error = $2 WHERE id = $1",
            )
            .bind(unit.id)
            .bind(e.to_string())
            .execute(&state_bg.pool)
            .await;
        }
        refresh_topic_generation_status(&state_bg.pool, topic_id).await;
    });

    Ok(())
}

async fn set_unit_stage(pool: &PgPool, unit_id: Uuid, stage: &str) {
    let _ = sqlx::query("UPDATE units SET generation_stage = $2 WHERE id = $1")
        .bind(unit_id)
        .bind(stage)
        .execute(pool)
        .await;
}

async fn generate_single_unit(
    state: &AppState,
    ai: &RuntimeAiConfig,
    topic: &TopicRow,
    unit: &UnitRow,
    outline: Option<&UnitOutline>,
    prior_takeaways: &mut Vec<String>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE units SET generation_status = 'generating', generation_stage = 'learn', generation_error = NULL WHERE id = $1",
    )
    .bind(unit.id)
    .execute(&state.pool)
    .await?;

    let existing_levels: Vec<LevelRow> =
        sqlx::query_as("SELECT * FROM levels WHERE unit_id = $1 ORDER BY order_index ASC")
            .bind(unit.id)
            .fetch_all(&state.pool)
            .await?;

    let stubs_json = if let Some(o) = outline {
        serde_json::to_string(&o.level_titles).unwrap_or_else(|_| "[]".to_string())
    } else {
        let stubs: Vec<Value> = existing_levels
            .iter()
            .map(|l| {
                json!({
                    "order_index": l.order_index,
                    "title": l.title,
                    "subtitle": l.subtitle,
                    "level_type": l.level_type
                })
            })
            .collect();
        serde_json::to_string(&stubs).unwrap_or_else(|_| "[]".to_string())
    };

    let objectives: Vec<String> =
        serde_json::from_value(unit.learning_objectives.clone()).unwrap_or_default();

    let docs: Vec<TopicDocumentRow> =
        sqlx::query_as("SELECT * FROM topic_documents WHERE topic_id = $1 ORDER BY created_at ASC")
            .bind(topic.id)
            .fetch_all(&state.pool)
            .await?;
    let doc_parts = stored_docs_to_gemini_parts(&docs);
    let doc_names: Vec<String> = docs.iter().map(|d| d.filename.clone()).collect();
    let sys_prompt =
        pedagogical_system_prompt_for(!docs.is_empty(), &topic.activity_mode, &topic.age_band);

    let prompt = stage2_unit_prompt(Stage2PromptParams {
        topic_title: &topic.title,
        topic_prompt: &topic.prompt,
        difficulty: &topic.difficulty,
        age_band: &topic.age_band,
        unit_order: unit.order_index,
        unit_title: &unit.title,
        unit_description: &unit.description,
        objectives: &objectives,
        level_stubs_json: &stubs_json,
        prior_takeaways,
        max_images_per_unit: ai.max_images_per_unit,
        activity_mode: &topic.activity_mode,
        document_names: &doc_names,
    });

    let mut resp: Stage2UnitResponse = generate_json_with_documents(
        &state.http,
        &ai.api_key,
        &ai.text_model_id,
        &sys_prompt,
        &doc_parts,
        &prompt,
    )
    .await?;

    if resp.levels.is_empty() {
        return Err(AppError::ExternalApi(format!(
            "AI returned 0 levels for Unit {}",
            unit.order_index
        )));
    }

    let max_imgs = if ai.image_generation_mode == "auto" {
        ai.max_images_per_unit.max(0) as usize
    } else {
        0
    };
    enforce_image_budget(&mut resp.levels, max_imgs);

    set_unit_stage(&state.pool, unit.id, "review").await;
    let mut unit_report = review_and_score_unit(
        &state.http,
        ai,
        &topic.title,
        &topic.prompt,
        &unit.title,
        &doc_parts,
        &doc_names,
        &resp.levels,
    )
    .await;

    set_unit_stage(&state.pool, unit.id, "score").await;
    if !unit_report.passed {
        if let Ok(mut repaired) = repair_unit_levels(
            &state.http,
            ai,
            &topic.title,
            &topic.prompt,
            &unit.title,
            &doc_parts,
            &doc_names,
            &resp.levels,
            &unit_report.issues,
        )
        .await
        {
            enforce_image_budget(&mut repaired, max_imgs);
            resp.levels = repaired;
            let mut re_scored = review_and_score_unit(
                &state.http,
                ai,
                &topic.title,
                &topic.prompt,
                &unit.title,
                &doc_parts,
                &doc_names,
                &resp.levels,
            )
            .await;
            re_scored.retried = true;
            unit_report = re_scored;
        }
    }
    let unit_report_json = serde_json::to_value(&unit_report).ok();

    let mut image_jobs: Vec<(Uuid, String)> = Vec::new();
    let mut tx = state.pool.begin().await?;

    for (idx, lvl) in resp.levels.iter_mut().enumerate() {
        let lvl_order = (idx + 1) as i32;
        let existing = existing_levels.iter().find(|e| e.order_index == lvl_order);
        normalize_level_content(&mut lvl.content);
        let content_val = serde_json::to_value(&lvl.content).unwrap_or_else(|_| json!({}));
        let image_status = if lvl.needs_image { "pending" } else { "none" };
        let lvl_type = normalize_level_type(&lvl.level_type);
        let lvl_diff = default_level_difficulty(lvl_order, lvl_type);

        let level_id = if let Some(ex) = existing {
            sqlx::query(
                r#"
                UPDATE levels
                SET title = $2, subtitle = $3, level_type = $4, difficulty = $5, xp_reward = $6,
                    needs_image = $7, image_prompt = $8, image_status = $9, content_json = $10
                WHERE id = $1
                "#,
            )
            .bind(ex.id)
            .bind(&lvl.title)
            .bind(&lvl.subtitle)
            .bind(lvl_type)
            .bind(lvl_diff)
            .bind(lvl.xp_reward.clamp(10, 60))
            .bind(lvl.needs_image)
            .bind(&lvl.image_prompt)
            .bind(image_status)
            .bind(content_val)
            .execute(&mut *tx)
            .await?;
            ex.id
        } else {
            let new_id = Uuid::new_v4();
            sqlx::query(
                r#"
                INSERT INTO levels (
                    id, unit_id, topic_id, order_index, title, subtitle,
                    level_type, difficulty, xp_reward, needs_image, image_prompt,
                    image_status, content_json
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
                "#,
            )
            .bind(new_id)
            .bind(unit.id)
            .bind(topic.id)
            .bind(lvl_order)
            .bind(&lvl.title)
            .bind(&lvl.subtitle)
            .bind(lvl_type)
            .bind(lvl_diff)
            .bind(lvl.xp_reward.clamp(10, 60))
            .bind(lvl.needs_image)
            .bind(&lvl.image_prompt)
            .bind(image_status)
            .bind(content_val)
            .execute(&mut *tx)
            .await?;
            new_id
        };

        if lvl.needs_image {
            if let Some(p) = &lvl.image_prompt {
                image_jobs.push((level_id, p.clone()));
            }
        }
    }

    let next_stage = if ai.image_generation_mode == "auto" && !image_jobs.is_empty() {
        "images"
    } else {
        "ready"
    };

    sqlx::query(
        "UPDATE units SET generation_status = 'ready', generation_stage = $2, quality_score = $3, quality_report = $4, generation_error = NULL WHERE id = $1",
    )
    .bind(unit.id)
    .bind(next_stage)
    .bind(unit_report.overall_score)
    .bind(&unit_report_json)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    prior_takeaways.extend(extract_takeaways_from_levels(&resp.levels));

    if ai.image_generation_mode == "auto" && !image_jobs.is_empty() {
        for (level_id, img_prompt) in image_jobs {
            if let Err(e) = process_level_image(state, ai, level_id, &img_prompt).await {
                tracing::warn!("Image generation failed for level {level_id}: {e}");
            }
        }
        set_unit_stage(&state.pool, unit.id, "ready").await;
    }

    Ok(())
}

pub async fn process_level_image(
    state: &AppState,
    ai: &RuntimeAiConfig,
    level_id: Uuid,
    prompt: &str,
) -> Result<String, AppError> {
    let result = generate_image(&state.http, &ai.api_key, &ai.image_model_id, prompt).await;
    match result {
        Ok((bytes, mime)) => {
            let url = save_level_image(state, level_id, &bytes, &mime).await?;
            sqlx::query(
                "UPDATE levels SET image_url = $2, image_status = 'ready', needs_image = TRUE WHERE id = $1",
            )
            .bind(level_id)
            .bind(&url)
            .execute(&state.pool)
            .await?;
            Ok(url)
        }
        Err(err) => {
            let _ = sqlx::query("UPDATE levels SET image_status = 'failed' WHERE id = $1")
                .bind(level_id)
                .execute(&state.pool)
                .await;
            Err(err)
        }
    }
}

pub async fn refresh_topic_generation_status(pool: &PgPool, topic_id: Uuid) {
    let statuses: Vec<(String,)> =
        match sqlx::query_as("SELECT generation_status FROM units WHERE topic_id = $1")
            .bind(topic_id)
            .fetch_all(pool)
            .await
        {
            Ok(s) => s,
            Err(_) => return,
        };

    let any_pending_or_gen = statuses
        .iter()
        .any(|(s,)| s == "pending" || s == "generating");
    let any_failed = statuses.iter().any(|(s,)| s == "failed");

    let next_status = if any_pending_or_gen {
        "generating"
    } else if any_failed {
        "partial_failed"
    } else {
        "ready"
    };

    let avg_quality: Option<i32> = sqlx::query_scalar(
        "SELECT ROUND(AVG(quality_score))::INTEGER FROM units WHERE topic_id = $1 AND generation_status = 'ready' AND quality_score IS NOT NULL",
    )
    .bind(topic_id)
    .fetch_one(pool)
    .await
    .ok()
    .flatten();

    let _ = sqlx::query(
        "UPDATE topics SET generation_status = $2, quality_score = COALESCE($3, quality_score), updated_at = NOW() WHERE id = $1",
    )
    .bind(topic_id)
    .bind(next_status)
    .bind(avg_quality)
    .execute(pool)
    .await;
}

pub async fn recover_interrupted_jobs(pool: &PgPool) {
    let _ = sqlx::query(
        "UPDATE units SET generation_status = 'failed', generation_stage = 'failed', generation_error = 'Interrupted by server restart — click Retry' WHERE generation_status IN ('pending', 'generating')",
    )
    .execute(pool)
    .await;

    let _ = sqlx::query("UPDATE levels SET image_status = 'failed' WHERE image_status = 'pending'")
        .execute(pool)
        .await;

    let topic_ids: Vec<(Uuid,)> =
        sqlx::query_as("SELECT id FROM topics WHERE generation_status = 'generating'")
            .fetch_all(pool)
            .await
            .unwrap_or_default();

    for (tid,) in topic_ids {
        refresh_topic_generation_status(pool, tid).await;
    }
}

async fn load_prior_takeaways(pool: &PgPool, topic_id: Uuid, before_unit_order: i32) -> Vec<String> {
    let rows: Vec<(Option<Value>,)> = sqlx::query_as(
        r#"
        SELECT l.content_json
        FROM levels l
        JOIN units u ON u.id = l.unit_id
        WHERE l.topic_id = $1 AND u.order_index < $2 AND l.content_json IS NOT NULL
        ORDER BY u.order_index ASC, l.order_index ASC
        "#,
    )
    .bind(topic_id)
    .bind(before_unit_order)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    let mut out = Vec::new();
    for (val,) in rows {
        if let Some(v) = val {
            if let Ok(content) = serde_json::from_value::<LevelContentJson>(v) {
                for card in content.concept_cards {
                    out.push(format!("{}: {}", card.title, card.key_takeaway));
                }
            }
        }
    }
    out.into_iter().take(10).collect()
}

fn extract_takeaways_from_levels(levels: &[GeneratedLevelSpec]) -> Vec<String> {
    levels
        .iter()
        .flat_map(|l| l.content.concept_cards.iter())
        .map(|c| format!("{}: {}", c.title, c.key_takeaway))
        .take(8)
        .collect()
}

fn normalize_level_type(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "practice" => "practice",
        "boss_review" | "boss" | "review" => "boss_review",
        _ => "lesson",
    }
}

fn default_level_stubs() -> Vec<crate::models::curriculum::UnitOutlineLevelStub> {
    use crate::models::curriculum::UnitOutlineLevelStub;
    vec![
        UnitOutlineLevelStub {
            order_index: 1,
            title: "Core Foundations".into(),
            subtitle: "Mental model & key ideas".into(),
            level_type: "lesson".into(),
        },
        UnitOutlineLevelStub {
            order_index: 2,
            title: "Deeper Mechanics".into(),
            subtitle: "Patterns & nuances".into(),
            level_type: "lesson".into(),
        },
        UnitOutlineLevelStub {
            order_index: 3,
            title: "Active Practice".into(),
            subtitle: "Mixed recall drills".into(),
            level_type: "practice".into(),
        },
        UnitOutlineLevelStub {
            order_index: 4,
            title: "Unit Boss Challenge".into(),
            subtitle: "Mastery checkpoint".into(),
            level_type: "boss_review".into(),
        },
    ]
}
