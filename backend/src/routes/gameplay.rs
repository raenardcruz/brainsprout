use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::AuthUser,
    models::{
        curriculum::LevelContentJson,
        topic::{
            LevelRow, MistakeReviewDto, ReviewMistakeRequest, ReviewMistakeResponse,
            SubmitLevelRequest, SubmitLevelResponse,
        },
        user::UserRow,
    },
    services::{
        fog::level_reward_for_difficulty,
        island_layout::ensure_user_island_initialized,
        spaced_repetition::{calculate_level_rewards, compute_streak, next_sm2_schedule},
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
    let (new_streak, new_longest) = compute_streak(
        user.current_streak,
        user.longest_streak,
        user.last_active_date,
        today,
    );
    let xp_to_add = if was_already_completed {
        (xp_earned / 2).max(5)
    } else {
        xp_earned
    };
    let next_hearts = req.hearts_remaining.clamp(1, 5);

    let updated_user: UserRow = sqlx::query_as(
        r#"
        UPDATE users
        SET total_xp = total_xp + $2,
            current_streak = $3,
            longest_streak = $4,
            last_active_date = $5,
            hearts = $6
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(auth.id)
    .bind(xp_to_add)
    .bind(new_streak)
    .bind(new_longest)
    .bind(today)
    .bind(next_hearts)
    .fetch_one(&mut *tx)
    .await?;

    // Queue missed exercises into spaced repetition deck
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
                            times_missed, interval_days, ease_factor, next_review_at, last_missed_at
                        )
                        VALUES ($1, $2, $3, $4, $5, $6, 1, 1, 2.5, NOW(), NOW())
                        ON CONFLICT (user_id, level_id, exercise_id)
                        DO UPDATE SET
                            times_missed = user_mistake_reviews.times_missed + 1,
                            interval_days = 1,
                            next_review_at = NOW(),
                            last_missed_at = NOW(),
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

    sqlx::query(
        r#"
        UPDATE user_mistake_reviews
        SET times_reviewed = times_reviewed + 1,
            interval_days = $2,
            ease_factor = $3,
            next_review_at = $4
        WHERE id = $1
        "#,
    )
    .bind(row.id)
    .bind(next_interval)
    .bind(next_ease)
    .bind(next_review_at)
    .execute(&state.pool)
    .await?;

    let xp_earned = if req.was_correct { 10 } else { 2 };
    let heart_delta = if req.was_correct { 1 } else { 0 };

    let (hearts,): (i32,) = sqlx::query_as(
        r#"
        UPDATE users
        SET total_xp = total_xp + $2,
            hearts = LEAST(5, hearts + $3)
        WHERE id = $1
        RETURNING hearts
        "#,
    )
    .bind(auth.id)
    .bind(xp_earned)
    .bind(heart_delta)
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
