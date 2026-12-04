use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::{Datelike, Duration, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::AuthUser,
    models::{
        curriculum::LevelContentJson,
        topic::{
            CopilotActivityDayDto, CopilotInsightsResponse, CopilotTopicBreakdownDto,
            CopilotTrickyConceptDto, LevelRow, MistakeReviewDto, ReviewMistakeRequest,
            ReviewMistakeResponse, SubmitLevelRequest, SubmitLevelResponse,
        },
        user::UserRow,
    },
    services::{
        fog::{compute_fog, level_reward_for_difficulty},
        island_layout::ensure_user_island_initialized,
        spaced_repetition::{
            calculate_level_rewards, compute_streak_with_grace, next_sm2_schedule,
        },
    },
    state::AppState,
};

pub async fn submit_level(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((topic_id, level_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<SubmitLevelRequest>,
) -> Result<Json<SubmitLevelResponse>, AppError> {
    let enrolled: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM topic_enrollments WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_optional(&state.pool)
    .await?;

    if enrolled.is_none() {
        return Err(AppError::Forbidden("You are not enrolled in this topic".to_string()));
    }

    let (topic_biome,): (String,) = sqlx::query_as("SELECT biome FROM topics WHERE id = $1")
        .bind(topic_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;

    let level: LevelRow =
        sqlx::query_as("SELECT * FROM levels WHERE id = $1 AND topic_id = $2")
            .bind(level_id)
            .bind(topic_id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| AppError::NotFound("Level not found".to_string()))?;

    let (xp_earned, score_earned, stars) =
        calculate_level_rewards(level.xp_reward, req.accuracy, req.max_combo);
    let final_score = score_earned.max(req.score);

    let mut tx = state.pool.begin().await?;

    let prev_prog: Option<(bool, bool)> = sqlx::query_as(
        "SELECT completed, island_reward_claimed FROM user_level_progress WHERE user_id = $1 AND level_id = $2",
    )
    .bind(auth.id)
    .bind(level_id)
    .fetch_optional(&mut *tx)
    .await?;
    let was_already_completed = prev_prog.map(|(c, _)| c).unwrap_or(false);
    let was_island_reward_claimed = prev_prog.map(|(_, r)| r).unwrap_or(false);

    let (_, _, wood_base, stone_base, shield_base) = level_reward_for_difficulty(&level.difficulty);
    let reward_newly_claimed = !was_island_reward_claimed;
    let (wood_reward, stone_reward, shield_reward) = if reward_newly_claimed {
        (wood_base, stone_base, shield_base)
    } else {
        (0, 0, 0)
    };

    sqlx::query(
        r#"
        INSERT INTO user_level_progress (
            id, user_id, topic_id, level_id, completed,
            best_score, best_accuracy, stars, xp_earned, attempts, island_reward_claimed, completed_at, updated_at
        )
        VALUES ($1, $2, $3, $4, TRUE, $5, $6, $7, $8, 1, TRUE, NOW(), NOW())
        ON CONFLICT (user_id, level_id)
        DO UPDATE SET
            completed = TRUE,
            best_score = GREATEST(user_level_progress.best_score, EXCLUDED.best_score),
            best_accuracy = GREATEST(user_level_progress.best_accuracy, EXCLUDED.best_accuracy),
            stars = GREATEST(user_level_progress.stars, EXCLUDED.stars),
            xp_earned = user_level_progress.xp_earned + EXCLUDED.xp_earned,
            attempts = user_level_progress.attempts + 1,
            island_reward_claimed = TRUE,
            completed_at = COALESCE(user_level_progress.completed_at, NOW()),
            updated_at = NOW()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(auth.id)
    .bind(topic_id)
    .bind(level_id)
    .bind(final_score)
    .bind(req.accuracy)
    .bind(stars)
    .bind(xp_earned)
    .execute(&mut *tx)
    .await?;

    // Recompute enrollment totals and grant per-island Wood/Stone/Shield rewards
    let (island_wood, island_stone, island_shields): (i32, i32, i32) = sqlx::query_as(
        r#"
        UPDATE topic_enrollments
        SET total_xp = COALESCE((SELECT SUM(xp_earned) FROM user_level_progress WHERE user_id = $1 AND topic_id = $2), 0),
            total_score = COALESCE((SELECT SUM(best_score) FROM user_level_progress WHERE user_id = $1 AND topic_id = $2), 0),
            levels_completed = COALESCE((SELECT COUNT(*) FROM user_level_progress WHERE user_id = $1 AND topic_id = $2 AND completed = TRUE), 0),
            island_wood = island_wood + $3,
            island_stone = island_stone + $4,
            island_shields = island_shields + $5,
            last_played_at = NOW()
        WHERE user_id = $1 AND topic_id = $2
        RETURNING island_wood, island_stone, island_shields
        "#,
    )
    .bind(auth.id)
    .bind(topic_id)
    .bind(wood_reward)
    .bind(stone_reward)
    .bind(shield_reward)
    .fetch_one(&mut *tx)
    .await?;

    // Ensure 3D island state exists for this user+topic and mark unit built if all levels completed
    ensure_user_island_initialized(&mut tx, auth.id, topic_id, &topic_biome).await?;

    let (unit_total_levels,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM levels WHERE unit_id = $1",
    )
    .bind(level.unit_id)
    .fetch_one(&mut *tx)
    .await?;

    let (unit_completed_levels,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM levels l
        JOIN user_level_progress p ON p.level_id = l.id AND p.user_id = $1
        WHERE l.unit_id = $2 AND p.completed = TRUE
        "#,
    )
    .bind(auth.id)
    .bind(level.unit_id)
    .fetch_one(&mut *tx)
    .await?;

    let unit_completed = unit_total_levels > 0 && unit_completed_levels >= unit_total_levels;
    if unit_completed {
        sqlx::query(
            r#"
            UPDATE user_unit_island_state
            SET mastery_level = GREATEST(mastery_level, 1),
                last_reviewed_at = COALESCE(last_reviewed_at, NOW()),
                next_review_at = COALESCE(next_review_at, NOW() + INTERVAL '1 day'),
                updated_at = NOW()
            WHERE user_id = $1 AND unit_id = $2
            "#,
        )
        .bind(auth.id)
        .bind(level.unit_id)
        .execute(&mut *tx)
        .await?;
    }

    // Update user streak, XP, and hearts
    let user: UserRow = sqlx::query_as("SELECT * FROM users WHERE id = $1")
        .bind(auth.id)
        .fetch_one(&mut *tx)
        .await?;

    let today = Utc::now().date_naive();
    let streak_outcome = compute_streak_with_grace(
        user.current_streak,
        user.longest_streak,
        user.last_active_date,
        today,
        user.streak_freezes_remaining,
    );
    let xp_to_add = if was_already_completed {
        (xp_earned / 2).max(5)
    } else {
        xp_earned
    };

    sqlx::query(
        r#"
        INSERT INTO user_activity_days (user_id, activity_date, xp_earned, levels_completed)
        VALUES ($1, $2, $3, 1)
        ON CONFLICT (user_id, activity_date)
        DO UPDATE SET
            xp_earned = user_activity_days.xp_earned + EXCLUDED.xp_earned,
            levels_completed = user_activity_days.levels_completed + 1
        "#,
    )
    .bind(auth.id)
    .bind(today)
    .bind(xp_to_add)
    .execute(&mut *tx)
    .await?;

    let week_cutoff = today - Duration::days(6);
    let (weekly_active_days_i64,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM user_activity_days WHERE user_id = $1 AND activity_date >= $2",
    )
    .bind(auth.id)
    .bind(week_cutoff)
    .fetch_one(&mut *tx)
    .await?;
    let weekly_active_days = weekly_active_days_i64 as i32;

    let next_freezes = if weekly_active_days >= user.weekly_streak_goal {
        streak_outcome.freezes_remaining.max(1).min(2)
    } else {
        streak_outcome.freezes_remaining
    };

    let next_hearts = if user.practice_mode != "challenge" {
        5
    } else {
        req.hearts_remaining.clamp(1, 5)
    };

    let updated_user: UserRow = sqlx::query_as(
        r#"
        UPDATE users
        SET total_xp = total_xp + $2,
            current_streak = $3,
            longest_streak = $4,
            last_active_date = $5,
            hearts = $6,
            streak_freezes_remaining = $7
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(auth.id)
    .bind(xp_to_add)
    .bind(streak_outcome.current_streak)
    .bind(streak_outcome.longest_streak)
    .bind(today)
    .bind(next_hearts)
    .bind(next_freezes)
    .fetch_one(&mut *tx)
    .await?;

    // Queue missed exercises into spaced repetition deck, and resolve any previously missed
    // exercises in this level that the learner answered cleanly on this run.
    let mut queued_mistakes = 0usize;
    if let Some(content_val) = level.content_json {
        if let Ok(content) = serde_json::from_value::<LevelContentJson>(content_val) {
            for missed_id in &req.missed_exercise_ids {
                if let Some(ex) = content.exercises.iter().find(|e| e.id() == missed_id) {
                    let snapshot = serde_json::to_value(ex).unwrap_or_else(|_| json!({}));
                    sqlx::query(
                        r#"
                        INSERT INTO user_mistake_reviews (
                            id, user_id, topic_id, level_id, exercise_id, exercise_snapshot,
                            times_missed, interval_days, ease_factor, next_review_at, last_missed_at, resolved
                        )
                        VALUES ($1, $2, $3, $4, $5, $6, 1, 1, 2.5, NOW(), NOW(), FALSE)
                        ON CONFLICT (user_id, level_id, exercise_id)
                        DO UPDATE SET
                            times_missed = user_mistake_reviews.times_missed + 1,
                            interval_days = 1,
                            next_review_at = NOW(),
                            last_missed_at = NOW(),
                            resolved = FALSE,
                            exercise_snapshot = EXCLUDED.exercise_snapshot
                        "#,
                    )
                    .bind(Uuid::new_v4())
                    .bind(auth.id)
                    .bind(topic_id)
                    .bind(level_id)
                    .bind(missed_id)
                    .bind(snapshot)
                    .execute(&mut *tx)
                    .await?;
                    queued_mistakes += 1;
                }
            }

            for ex in &content.exercises {
                let ex_id = ex.id();
                if !req.missed_exercise_ids.iter().any(|id| id == ex_id) {
                    sqlx::query(
                        r#"
                        UPDATE user_mistake_reviews
                        SET resolved = TRUE,
                            times_reviewed = times_reviewed + 1,
                            next_review_at = GREATEST(next_review_at, NOW() + INTERVAL '3 days')
                        WHERE user_id = $1 AND level_id = $2 AND exercise_id = $3 AND resolved = FALSE
                        "#,
                    )
                    .bind(auth.id)
                    .bind(level_id)
                    .bind(ex_id)
                    .execute(&mut *tx)
                    .await?;
                }
            }
        }
    }

    tx.commit().await?;

    Ok(Json(SubmitLevelResponse {
        xp_earned: xp_to_add,
        score_earned: final_score,
        stars,
        user_total_xp: updated_user.total_xp,
        current_streak: updated_user.current_streak,
        longest_streak: updated_user.longest_streak,
        hearts: updated_user.hearts,
        queued_mistakes,
        wood_reward,
        stone_reward,
        shield_reward,
        reward_newly_claimed,
        unit_completed,
        island_wood,
        island_stone,
        island_shields,
        weekly_active_days,
        weekly_streak_goal: updated_user.weekly_streak_goal,
        streak_freezes_remaining: updated_user.streak_freezes_remaining,
        streak_freeze_used: streak_outcome.freeze_used,
    }))
}

pub async fn list_topic_mistakes(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(topic_id): Path<Uuid>,
) -> Result<Json<Vec<MistakeReviewDto>>, AppError> {
    let rows: Vec<MistakeReviewDto> = sqlx::query_as(
        r#"
        SELECT m.id, m.topic_id, m.level_id, m.exercise_id, m.exercise_snapshot,
               m.times_missed, m.times_reviewed, m.interval_days, m.next_review_at,
               t.title AS topic_title, l.title AS level_title
        FROM user_mistake_reviews m
        JOIN topics t ON t.id = m.topic_id
        JOIN levels l ON l.id = m.level_id
        WHERE m.user_id = $1 AND m.topic_id = $2 AND m.next_review_at <= NOW()
        ORDER BY m.next_review_at ASC
        LIMIT 15
        "#,
    )
    .bind(auth.id)
    .bind(topic_id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(rows))
}

pub async fn list_all_due_mistakes(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<MistakeReviewDto>>, AppError> {
    let rows: Vec<MistakeReviewDto> = sqlx::query_as(
        r#"
        SELECT m.id, m.topic_id, m.level_id, m.exercise_id, m.exercise_snapshot,
               m.times_missed, m.times_reviewed, m.interval_days, m.next_review_at,
               t.title AS topic_title, l.title AS level_title
        FROM user_mistake_reviews m
        JOIN topics t ON t.id = m.topic_id
        JOIN levels l ON l.id = m.level_id
        WHERE m.user_id = $1 AND m.next_review_at <= NOW()
        ORDER BY m.next_review_at ASC
        LIMIT 20
        "#,
    )
    .bind(auth.id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(rows))
}

pub async fn review_mistake(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(mistake_id): Path<Uuid>,
    Json(req): Json<ReviewMistakeRequest>,
) -> Result<Json<ReviewMistakeResponse>, AppError> {
    #[derive(sqlx::FromRow)]
    struct Row {
        id: Uuid,
        level_id: Uuid,
        interval_days: i32,
        ease_factor: f32,
        times_reviewed: i32,
    }

    let row: Row = sqlx::query_as(
        "SELECT id, level_id, interval_days, ease_factor, times_reviewed FROM user_mistake_reviews WHERE id = $1 AND user_id = $2",
    )
    .bind(mistake_id)
    .bind(auth.id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Mistake item not found".to_string()))?;

    let (next_interval, next_ease, next_review_at) = next_sm2_schedule(
        row.interval_days,
        row.ease_factor,
        row.times_reviewed,
        req.was_correct,
        Utc::now(),
    );

    if req.was_correct {
        sqlx::query(
            r#"
            UPDATE user_mistake_reviews
            SET times_reviewed = times_reviewed + 1,
                interval_days = $2,
                ease_factor = $3,
                next_review_at = $4,
                resolved = TRUE
            WHERE id = $1
            "#,
        )
        .bind(row.id)
        .bind(next_interval)
        .bind(next_ease)
        .bind(next_review_at)
        .execute(&state.pool)
        .await?;
    } else {
        sqlx::query(
            r#"
            UPDATE user_mistake_reviews
            SET times_reviewed = times_reviewed + 1,
                times_missed = times_missed + 1,
                last_missed_at = NOW(),
                interval_days = $2,
                ease_factor = $3,
                next_review_at = $4,
                resolved = FALSE
            WHERE id = $1
            "#,
        )
        .bind(row.id)
        .bind(next_interval)
        .bind(next_ease)
        .bind(next_review_at)
        .execute(&state.pool)
        .await?;
    }

    let xp_earned = if req.was_correct { 10 } else { 2 };
    let heart_delta = if req.was_correct { 1 } else { 0 };
    let today = Utc::now().date_naive();

    let user: UserRow = sqlx::query_as("SELECT * FROM users WHERE id = $1")
        .bind(auth.id)
        .fetch_one(&state.pool)
        .await?;
    let streak_outcome = compute_streak_with_grace(
        user.current_streak,
        user.longest_streak,
        user.last_active_date,
        today,
        user.streak_freezes_remaining,
    );

    let _ = sqlx::query(
        r#"
        INSERT INTO user_activity_days (user_id, activity_date, xp_earned, levels_completed)
        VALUES ($1, $2, $3, 0)
        ON CONFLICT (user_id, activity_date)
        DO UPDATE SET
            xp_earned = user_activity_days.xp_earned + EXCLUDED.xp_earned
        "#,
    )
    .bind(auth.id)
    .bind(today)
    .bind(xp_earned)
    .execute(&state.pool)
    .await;

    let (hearts,): (i32,) = sqlx::query_as(
        r#"
        UPDATE users
        SET total_xp = total_xp + $2,
            hearts = LEAST(5, hearts + $3),
            current_streak = $4,
            longest_streak = $5,
            last_active_date = $6,
            streak_freezes_remaining = $7
        WHERE id = $1
        RETURNING hearts
        "#,
    )
    .bind(auth.id)
    .bind(xp_earned)
    .bind(heart_delta)
    .bind(streak_outcome.current_streak)
    .bind(streak_outcome.longest_streak)
    .bind(today)
    .bind(streak_outcome.freezes_remaining)
    .fetch_one(&state.pool)
    .await?;

    // Sync with 3D Island Fog of Forgetting: if this unit has no remaining due mistakes, gently push back its Fog timer
    if req.was_correct {
        if let Ok(Some((unit_id,))) =
            sqlx::query_as::<_, (Uuid,)>("SELECT unit_id FROM levels WHERE id = $1")
                .bind(row.level_id)
                .fetch_optional(&state.pool)
                .await
        {
            let remaining_due: (i64,) = sqlx::query_as(
                r#"
                SELECT COUNT(*)
                FROM user_mistake_reviews m
                JOIN levels l ON l.id = m.level_id
                WHERE m.user_id = $1 AND l.unit_id = $2 AND m.next_review_at <= NOW()
                "#,
            )
            .bind(auth.id)
            .bind(unit_id)
            .fetch_one(&state.pool)
            .await
            .unwrap_or((1,));

            if remaining_due.0 == 0 {
                let _ = sqlx::query(
                    r#"
                    UPDATE user_unit_island_state
                    SET last_reviewed_at = NOW(),
                        next_review_at = GREATEST(COALESCE(next_review_at, NOW()), NOW() + INTERVAL '1 day'),
                        updated_at = NOW()
                    WHERE user_id = $1 AND unit_id = $2
                    "#,
                )
                .bind(auth.id)
                .bind(unit_id)
                .execute(&state.pool)
                .await;
            }
        }
    }

    Ok(Json(ReviewMistakeResponse {
        xp_earned,
        hearts,
        next_interval_days: next_interval,
        next_review_at,
    }))
}

pub async fn refill_hearts(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Value>, AppError> {
    let (hearts,): (i32,) =
        sqlx::query_as("UPDATE users SET hearts = 5 WHERE id = $1 RETURNING hearts")
            .bind(auth.id)
            .fetch_one(&state.pool)
            .await?;
    Ok(Json(json!({ "hearts": hearts })))
}

#[derive(Debug, Deserialize)]
pub struct CopilotQuery {
    pub user_id: Option<Uuid>,
}

pub async fn get_copilot_insights(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<CopilotQuery>,
) -> Result<Json<CopilotInsightsResponse>, AppError> {
    if !auth.can_view_copilot() {
        return Err(AppError::Forbidden(
            "Students cannot access Co-Pilot insights".to_string(),
        ));
    }

    let target_user_id = match q.user_id {
        Some(uid) if uid != auth.id => {
            if !auth.is_admin {
                let in_account: Option<(Uuid,)> = sqlx::query_as(
                    "SELECT id FROM account_memberships WHERE user_id = $1 AND account_id = $2",
                )
                .bind(uid)
                .bind(auth.account_id)
                .fetch_optional(&state.pool)
                .await?;
                if in_account.is_none() {
                    return Err(AppError::Forbidden(
                        "Cannot inspect learners outside your account".to_string(),
                    ));
                }
                if auth.role == "parent" {
                    let linked: Option<(Uuid,)> = sqlx::query_as(
                        "SELECT id FROM parent_student_links WHERE account_id = $1 AND parent_id = $2 AND student_id = $3",
                    )
                    .bind(auth.account_id)
                    .bind(auth.id)
                    .bind(uid)
                    .fetch_optional(&state.pool)
                    .await?;
                    if linked.is_none() {
                        return Err(AppError::Forbidden(
                            "Parents can only inspect Co-Pilot insights for their linked children"
                                .to_string(),
                        ));
                    }
                }
            }
            uid
        }
        _ => auth.id,
    };

    let learner: UserRow = sqlx::query_as("SELECT * FROM users WHERE id = $1")
        .bind(target_user_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Learner not found".to_string()))?;

    let now = Utc::now();
    let today = now.date_naive();
    let week_start = today - Duration::days(6);

    #[derive(sqlx::FromRow)]
    struct DayRow {
        activity_date: NaiveDate,
        xp_earned: i32,
        levels_completed: i32,
    }

    let day_rows: Vec<DayRow> = sqlx::query_as(
        r#"
        SELECT activity_date, xp_earned, levels_completed
        FROM user_activity_days
        WHERE user_id = $1 AND activity_date >= $2
        ORDER BY activity_date ASC
        "#,
    )
    .bind(target_user_id)
    .bind(week_start)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let mut activity_days = Vec::with_capacity(7);
    let mut weekly_active_days = 0i32;
    for offset in 0..7 {
        let d = week_start + Duration::days(offset);
        let found = day_rows.iter().find(|r| r.activity_date == d);
        let xp = found.map(|r| r.xp_earned).unwrap_or(0);
        let levels = found.map(|r| r.levels_completed).unwrap_or(0);
        let active = found.is_some();
        if active {
            weekly_active_days += 1;
        }
        activity_days.push(CopilotActivityDayDto {
            date: d.format("%Y-%m-%d").to_string(),
            weekday: d.weekday().to_string(),
            active,
            xp_earned: xp,
            levels_completed: levels,
        });
    }

    let (total_levels_completed, avg_acc_opt): (i64, Option<f64>) = sqlx::query_as(
        r#"
        SELECT
            COUNT(*) FILTER (WHERE completed = TRUE),
            AVG(best_accuracy::float8) FILTER (WHERE completed = TRUE)
        FROM user_level_progress
        WHERE user_id = $1
        "#,
    )
    .bind(target_user_id)
    .fetch_one(&state.pool)
    .await
    .unwrap_or((0, None));

    #[derive(sqlx::FromRow)]
    struct TrickyRow {
        id: Uuid,
        topic_id: Uuid,
        topic_title: String,
        level_id: Uuid,
        level_title: String,
        exercise_snapshot: Value,
        times_missed: i32,
        times_reviewed: i32,
        due_now: bool,
    }

    let tricky_rows: Vec<TrickyRow> = sqlx::query_as(
        r#"
        SELECT m.id, m.topic_id, t.title AS topic_title, m.level_id, l.title AS level_title,
               m.exercise_snapshot, m.times_missed, m.times_reviewed,
               (m.next_review_at <= NOW()) AS due_now
        FROM user_mistake_reviews m
        JOIN topics t ON t.id = m.topic_id
        JOIN levels l ON l.id = m.level_id
        WHERE m.user_id = $1 AND m.resolved = FALSE
        ORDER BY m.times_missed DESC, m.last_missed_at DESC
        LIMIT 15
        "#,
    )
    .bind(target_user_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let tricky_concepts: Vec<CopilotTrickyConceptDto> = tricky_rows
        .into_iter()
        .map(|r| {
            let exercise_type = r
                .exercise_snapshot
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("exercise")
                .to_string();
            let prompt = r
                .exercise_snapshot
                .get("prompt")
                .and_then(|v| v.as_str())
                .unwrap_or("Review this concept together")
                .to_string();
            let explanation = r
                .exercise_snapshot
                .get("explanation")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let misconception_note = r
                .exercise_snapshot
                .get("misconception_note")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            CopilotTrickyConceptDto {
                mistake_id: r.id,
                topic_id: r.topic_id,
                topic_title: r.topic_title,
                level_id: r.level_id,
                level_title: r.level_title,
                exercise_type,
                prompt,
                explanation,
                misconception_note,
                times_missed: r.times_missed,
                times_reviewed: r.times_reviewed,
                due_now: r.due_now,
            }
        })
        .collect();

    #[derive(sqlx::FromRow)]
    struct TopicAggRow {
        topic_id: Uuid,
        title: String,
        icon_emoji: String,
        age_band: String,
        levels_completed: i32,
        total_levels: i64,
        avg_accuracy: Option<f64>,
        tricky_count: i64,
        fog_shield_until: Option<chrono::DateTime<Utc>>,
    }

    let topic_rows: Vec<TopicAggRow> = sqlx::query_as(
        r#"
        SELECT
            t.id AS topic_id,
            t.title,
            t.icon_emoji,
            t.age_band,
            e.levels_completed,
            (SELECT COUNT(*) FROM levels l WHERE l.topic_id = t.id) AS total_levels,
            (SELECT AVG(p.best_accuracy::float8) FROM user_level_progress p WHERE p.user_id = $1 AND p.topic_id = t.id AND p.completed = TRUE) AS avg_accuracy,
            (SELECT COUNT(*) FROM user_mistake_reviews m WHERE m.user_id = $1 AND m.topic_id = t.id AND m.resolved = FALSE) AS tricky_count,
            e.fog_shield_until
        FROM topic_enrollments e
        JOIN topics t ON t.id = e.topic_id
        WHERE e.user_id = $1
        ORDER BY COALESCE(e.last_played_at, t.created_at) DESC
        "#,
    )
    .bind(target_user_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    #[derive(sqlx::FromRow)]
    struct UnitFogRow {
        topic_id: Uuid,
        next_review_at: Option<chrono::DateTime<Utc>>,
        total_levels: i64,
        completed_levels: i64,
    }

    let unit_fog_rows: Vec<UnitFogRow> = sqlx::query_as(
        r#"
        SELECT
            u.topic_id,
            s.next_review_at,
            (SELECT COUNT(*) FROM levels l WHERE l.unit_id = u.id) AS total_levels,
            (SELECT COUNT(*) FROM levels l JOIN user_level_progress p ON p.level_id = l.id AND p.user_id = $1 WHERE l.unit_id = u.id AND p.completed = TRUE) AS completed_levels
        FROM units u
        JOIN topic_enrollments e ON e.topic_id = u.topic_id AND e.user_id = $1
        LEFT JOIN user_unit_island_state s ON s.unit_id = u.id AND s.user_id = $1
        "#,
    )
    .bind(target_user_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let mut active_fog_units = 0usize;
    let mut topic_breakdown = Vec::with_capacity(topic_rows.len());
    for tr in topic_rows {
        let mut foggy_units = 0usize;
        for u in unit_fog_rows.iter().filter(|u| u.topic_id == tr.topic_id) {
            let status = if u.total_levels > 0 && u.completed_levels >= u.total_levels {
                "built"
            } else {
                "ready"
            };
            if compute_fog(status, u.next_review_at, tr.fog_shield_until, now).is_foggy {
                foggy_units += 1;
            }
        }
        active_fog_units += foggy_units;
        topic_breakdown.push(CopilotTopicBreakdownDto {
            topic_id: tr.topic_id,
            title: tr.title,
            icon_emoji: tr.icon_emoji,
            age_band: tr.age_band,
            levels_completed: tr.levels_completed,
            total_levels: tr.total_levels,
            avg_accuracy: tr.avg_accuracy.unwrap_or(0.0) as f32,
            tricky_count: tr.tricky_count,
            foggy_units,
            fog_shield_until: tr.fog_shield_until,
        });
    }

    Ok(Json(CopilotInsightsResponse {
        learner_id: learner.id,
        display_name: learner.display_name,
        username: learner.username,
        learner_age_band: learner.learner_age_band,
        practice_mode: learner.practice_mode,
        current_streak: learner.current_streak,
        weekly_active_days,
        weekly_streak_goal: learner.weekly_streak_goal,
        streak_freezes_remaining: learner.streak_freezes_remaining,
        total_xp: learner.total_xp,
        total_levels_completed,
        average_accuracy: avg_acc_opt.unwrap_or(0.0) as f32,
        active_fog_units,
        activity_days,
        tricky_concepts,
        topic_breakdown,
    }))
}
