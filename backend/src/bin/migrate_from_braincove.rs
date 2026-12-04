use std::collections::HashMap;

use chrono::{DateTime, Utc};
use rand::{distributions::Alphanumeric, Rng};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, FromRow};
use uuid::Uuid;

use brainsprout_backend::{
    models::{
        curriculum::{normalize_level_content, ConceptCard, Exercise, LevelContentJson},
        topic::LevelRow,
    },
    services::{
        fog::level_reward_for_difficulty,
        island_layout::{
            default_building_for_unit, default_level_difficulty, ensure_user_island_initialized,
            normalize_biome, pick_biome_for_topic_seed,
        },
    },
};

#[derive(Debug, Clone, Deserialize, Serialize)]
struct LegacyLevelQuestion {
    prompt: String,
    options: Vec<String>,
    correct_option: i32,
    #[serde(default)]
    explanation: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum BraincoveStoredQuestion {
    Exercise(Exercise),
    Legacy(LegacyLevelQuestion),
}

impl BraincoveStoredQuestion {
    fn into_exercise(self, idx: usize) -> Exercise {
        match self {
            BraincoveStoredQuestion::Exercise(ex) => ex,
            BraincoveStoredQuestion::Legacy(q) => Exercise::MultipleChoice {
                id: format!("ex{}", idx + 1),
                prompt: q.prompt,
                options: q.options,
                correct_index: q.correct_option.max(0) as usize,
                explanation: if q.explanation.trim().is_empty() {
                    "Review the concept card for details.".to_string()
                } else {
                    q.explanation
                },
                misconception_note: String::new(),
                hint: None,
                media: None,
            },
        }
    }
}

#[derive(Debug, FromRow)]
struct BcUser {
    id: Uuid,
    username: String,
    review_streak: i32,
}

#[derive(Debug, FromRow)]
struct BcIsland {
    id: Uuid,
    user_id: Uuid,
    name: String,
    description: String,
    difficulty: String,
    biome: String,
    wood: i32,
    stone: i32,
    shields: i32,
    position_x: f32,
    position_z: f32,
    sort_order: i32,
    published_library_id: Option<Uuid>,
    tags: Value,
    share_code: Option<String>,
    decor_initialized: bool,
}

#[derive(Debug, FromRow)]
struct BcLesson {
    id: Uuid,
    island_id: Uuid,
    title: String,
    building_type: String,
    summary_content: String,
    position_x: f32,
    position_y: f32,
    position_z: f32,
    sort_order: i32,
    mastery_level: i32,
    last_reviewed_at: Option<DateTime<Utc>>,
    next_review_at: Option<DateTime<Utc>>,
    is_decorative: bool,
    wood_cost: i32,
    stone_cost: i32,
    upgrade_level: i32,
}

#[derive(Debug, FromRow)]
struct BcUnitLevel {
    id: Uuid,
    lesson_id: Uuid,
    order_index: i32,
    title: String,
    subtitle: String,
    level_type: String,
    difficulty: String,
    concept_cards: Value,
    questions: Value,
    completed: bool,
    best_score: i32,
    attempts: i32,
    reward_claimed: bool,
    completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow)]
struct BcReviewQuestion {
    id: Uuid,
    lesson_id: Uuid,
    prompt: String,
    options: Value,
    correct_option: i32,
    explanation: String,
    is_ai_generated: bool,
    created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct BcDecor {
    id: Uuid,
    island_id: Uuid,
    asset_type: String,
    position_x: f32,
    position_y: f32,
    position_z: f32,
    rotation_y: f32,
    scale: f32,
}

fn gen_share_code() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(10)
        .map(char::from)
        .collect::<String>()
        .to_uppercase()
}

fn emoji_and_accent_for_island(title: &str) -> (&'static str, &'static str) {
    let lower = title.to_ascii_lowercase();
    if lower.contains("python") {
        ("🐍", "#0EA5E9")
    } else if lower.contains("bible") {
        ("📖", "#F59E0B")
    } else {
        ("🏝️", "#10B981")
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let brainsprout_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must point to brainsprout PostgreSQL database");
    let braincove_url = std::env::var("BRAINCOVE_DATABASE_URL").unwrap_or_else(|_| {
        if let Some((prefix, _)) = brainsprout_url.rsplit_once('/') {
            format!("{prefix}/braincove")
        } else {
            panic!("Set BRAINCOVE_DATABASE_URL");
        }
    });

    println!("Connecting to brainsprout DB...");
    let bs_pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&brainsprout_url)
        .await?;

    println!("Running SQLx migrations on brainsprout...");
    sqlx::migrate!("./migrations").run(&bs_pool).await?;

    println!("Connecting to braincove DB (read-only migration source)...");
    let bc_pool = PgPoolOptions::new()
        .max_connections(3)
        .connect(&braincove_url)
        .await?;

    // 1. Build Braincove user -> BrainSprout user mapping by username (fallback to admin)
    let bc_users: Vec<BcUser> =
        sqlx::query_as("SELECT id, username, review_streak FROM users")
            .fetch_all(&bc_pool)
            .await?;

    let bs_admin_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM users WHERE is_admin = TRUE ORDER BY created_at ASC LIMIT 1",
    )
    .fetch_one(&bs_pool)
    .await?;

    let mut user_map: HashMap<Uuid, Uuid> = HashMap::new();
    for u in &bc_users {
        let matched: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM users WHERE username = $1")
                .bind(u.username.trim().to_lowercase())
                .fetch_optional(&bs_pool)
                .await?;
        let target_uid = matched.unwrap_or(bs_admin_id);
        user_map.insert(u.id, target_uid);

        if u.review_streak > 0 {
            sqlx::query(
                "UPDATE users SET review_streak = GREATEST(review_streak, $2) WHERE id = $1",
            )
            .bind(target_uid)
            .bind(u.review_streak)
            .execute(&bs_pool)
            .await?;
        }
    }

    // 2. Migrate islands -> topics, lessons -> units, unit_levels -> levels
    let bc_islands: Vec<BcIsland> = sqlx::query_as(
        "SELECT id, user_id, name, description, difficulty, biome,
                wood, stone, shields, position_x, position_z, sort_order,
                published_library_id, tags, share_code, decor_initialized
         FROM islands
         ORDER BY sort_order ASC",
    )
    .fetch_all(&bc_pool)
    .await?;

    let mut migrated_islands = 0usize;
    for isl in bc_islands {
        let already_exists: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM topics WHERE id = $1)")
                .bind(isl.id)
                .fetch_one(&bs_pool)
                .await?;

        if already_exists {
            println!("Skipping already migrated island '{}' ({})", isl.name, isl.id);
            continue;
        }

        let owner_id = *user_map.get(&isl.user_id).unwrap_or(&bs_admin_id);
        let (icon_emoji, accent_color) = emoji_and_accent_for_island(&isl.name);
        let biome = normalize_biome(Some(&isl.biome));
        let share_code = isl
            .share_code
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(gen_share_code);
        let is_public = isl.published_library_id.is_some();

        let mut tx = bs_pool.begin().await?;

        sqlx::query(
            r#"
            INSERT INTO topics (
                id, creator_id, title, prompt, description, difficulty,
                icon_emoji, accent_color, learning_goal, activity_mode, biome, source_type,
                generation_status, share_code, share_link_enabled, is_public, published_at
            )
            VALUES (
                $1, $2, $3, $3, $4, $5,
                $6, $7, 'Master core concepts with spaced repetition & 3D island progression', 'auto', $8, 'imported',
                'ready', $9, FALSE, $10, CASE WHEN $10 THEN NOW() ELSE NULL END
            )
            "#,
        )
        .bind(isl.id)
        .bind(owner_id)
        .bind(&isl.name)
        .bind(&isl.description)
        .bind(&isl.difficulty)
        .bind(icon_emoji)
        .bind(accent_color)
        .bind(&biome)
        .bind(&share_code)
        .bind(is_public)
        .execute(&mut *tx)
        .await?;

        let tags: Vec<String> = serde_json::from_value(isl.tags.clone()).unwrap_or_default();
        brainsprout_backend::services::generator::sync_topic_tags_tx(&mut tx, isl.id, &tags)
            .await?;

        sqlx::query(
            r#"
            INSERT INTO topic_enrollments (
                id, user_id, topic_id, role,
                island_wood, island_stone, island_shields,
                island_pos_x, island_pos_z, island_sort_order, decor_initialized
            )
            VALUES ($1, $2, $3, 'owner', $4, $5, $6, $7, $8, $9, $10)
            ON CONFLICT (user_id, topic_id) DO NOTHING
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(owner_id)
        .bind(isl.id)
        .bind(isl.wood)
        .bind(isl.stone)
        .bind(isl.shields)
        .bind(isl.position_x)
        .bind(isl.position_z)
        .bind(isl.sort_order)
        .bind(isl.decor_initialized)
        .execute(&mut *tx)
        .await?;

        let bc_lessons: Vec<BcLesson> = sqlx::query_as(
            "SELECT id, island_id, title, building_type, summary_content,
                    position_x, position_y, position_z, sort_order,
                    mastery_level, last_reviewed_at, next_review_at,
                    is_decorative, wood_cost, stone_cost, upgrade_level
             FROM lessons
             WHERE island_id = $1
             ORDER BY sort_order ASC",
        )
        .bind(isl.id)
        .fetch_all(&bc_pool)
        .await?;

        let themes = ["green", "blue", "purple", "gold", "coral"];
        let mut unit_order = 0i32;

        for lesson in bc_lessons {
            if lesson.is_decorative {
                sqlx::query(
                    r#"
                    INSERT INTO user_island_structures (
                        id, user_id, topic_id, title, summary_content, building_type,
                        position_x, position_y, position_z, wood_cost, stone_cost
                    )
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
                    ON CONFLICT (id) DO NOTHING
                    "#,
                )
                .bind(lesson.id)
                .bind(owner_id)
                .bind(isl.id)
                .bind(&lesson.title)
                .bind(&lesson.summary_content)
                .bind(&lesson.building_type)
                .bind(lesson.position_x)
                .bind(lesson.position_y)
                .bind(lesson.position_z)
                .bind(lesson.wood_cost)
                .bind(lesson.stone_cost)
                .execute(&mut *tx)
                .await?;
                continue;
            }

            unit_order += 1;
            let theme = themes[((unit_order - 1) as usize) % themes.len()];
            sqlx::query(
                r#"
                INSERT INTO units (
                    id, topic_id, order_index, title, description, color_theme, building_type,
                    learning_objectives, generation_status
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, '[]'::jsonb, 'ready')
                "#,
            )
            .bind(lesson.id)
            .bind(isl.id)
            .bind(unit_order)
            .bind(&lesson.title)
            .bind(&lesson.summary_content)
            .bind(theme)
            .bind(&lesson.building_type)
            .execute(&mut *tx)
            .await?;

            sqlx::query(
                r#"
                INSERT INTO user_unit_island_state (
                    id, user_id, topic_id, unit_id, position_x, position_y, position_z,
                    upgrade_level, mastery_level, last_reviewed_at, next_review_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
                ON CONFLICT (user_id, unit_id) DO NOTHING
                "#,
            )
            .bind(Uuid::new_v4())
            .bind(owner_id)
            .bind(isl.id)
            .bind(lesson.id)
            .bind(lesson.position_x)
            .bind(lesson.position_y)
            .bind(lesson.position_z)
            .bind(lesson.upgrade_level.clamp(0, 3))
            .bind(lesson.mastery_level)
            .bind(lesson.last_reviewed_at)
            .bind(lesson.next_review_at)
            .execute(&mut *tx)
            .await?;

            let bc_levels: Vec<BcUnitLevel> = sqlx::query_as(
                "SELECT id, lesson_id, order_index, title, subtitle, level_type, difficulty,
                        concept_cards, questions, completed, best_score, attempts,
                        reward_claimed, completed_at
                 FROM unit_levels
                 WHERE lesson_id = $1
                 ORDER BY order_index ASC",
            )
            .bind(lesson.id)
            .fetch_all(&bc_pool)
            .await?;

            for ul in bc_levels {
                let concept_cards: Vec<ConceptCard> =
                    serde_json::from_value(ul.concept_cards).unwrap_or_default();
                let raw_questions: Vec<BraincoveStoredQuestion> =
                    serde_json::from_value(ul.questions).unwrap_or_default();
                let exercises: Vec<Exercise> = raw_questions
                    .into_iter()
                    .enumerate()
                    .map(|(i, q)| q.into_exercise(i))
                    .collect();

                let mut content = LevelContentJson {
                    concept_cards,
                    exercises,
                };
                normalize_level_content(&mut content);

                let xp_reward = match ul.level_type.as_str() {
                    "boss_review" => 35,
                    "practice" => 25,
                    _ => 20,
                };

                sqlx::query(
                    r#"
                    INSERT INTO levels (
                        id, unit_id, topic_id, order_index, title, subtitle,
                        level_type, difficulty, xp_reward, needs_image, image_status, content_json
                    )
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, FALSE, 'none', $10)
                    "#,
                )
                .bind(ul.id)
                .bind(lesson.id)
                .bind(isl.id)
                .bind(ul.order_index)
                .bind(&ul.title)
                .bind(&ul.subtitle)
                .bind(&ul.level_type)
                .bind(&ul.difficulty)
                .bind(xp_reward)
                .bind(serde_json::to_value(&content)?)
                .execute(&mut *tx)
                .await?;

                if ul.completed || ul.attempts > 0 {
                    let acc = (ul.best_score as f32 / 100.0).clamp(0.0, 1.0);
                    let stars = if acc >= 0.90 {
                        3
                    } else if acc >= 0.70 {
                        2
                    } else {
                        1
                    };
                    let earned_xp = if ul.completed { xp_reward } else { 0 };
                    sqlx::query(
                        r#"
                        INSERT INTO user_level_progress (
                            id, user_id, topic_id, level_id, completed,
                            best_score, best_accuracy, stars, xp_earned, attempts,
                            island_reward_claimed, completed_at, updated_at
                        )
                        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, NOW())
                        ON CONFLICT (user_id, level_id) DO NOTHING
                        "#,
                    )
                    .bind(Uuid::new_v4())
                    .bind(owner_id)
                    .bind(isl.id)
                    .bind(ul.id)
                    .bind(ul.completed)
                    .bind(ul.best_score)
                    .bind(acc)
                    .bind(stars)
                    .bind(earned_xp)
                    .bind(ul.attempts)
                    .bind(ul.reward_claimed)
                    .bind(ul.completed_at)
                    .execute(&mut *tx)
                    .await?;
                }
            }

            let bc_rqs: Vec<BcReviewQuestion> = sqlx::query_as(
                "SELECT id, lesson_id, prompt, options, correct_option, explanation, is_ai_generated, created_at
                 FROM review_questions WHERE lesson_id = $1",
            )
            .bind(lesson.id)
            .fetch_all(&bc_pool)
            .await?;

            for rq in bc_rqs {
                sqlx::query(
                    r#"
                    INSERT INTO unit_review_questions (
                        id, unit_id, prompt, options, correct_option, explanation, is_ai_generated, created_at
                    )
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                    ON CONFLICT (id) DO NOTHING
                    "#,
                )
                .bind(rq.id)
                .bind(rq.lesson_id)
                .bind(&rq.prompt)
                .bind(&rq.options)
                .bind(rq.correct_option)
                .bind(&rq.explanation)
                .bind(rq.is_ai_generated)
                .bind(rq.created_at)
                .execute(&mut *tx)
                .await?;
            }
        }

        let bc_decor: Vec<BcDecor> = sqlx::query_as(
            "SELECT id, island_id, asset_type, position_x, position_y, position_z, rotation_y, scale
             FROM island_decor WHERE island_id = $1",
        )
        .bind(isl.id)
        .fetch_all(&bc_pool)
        .await?;

        for dec in bc_decor {
            sqlx::query(
                r#"
                INSERT INTO user_island_decor (
                    id, user_id, topic_id, asset_type, position_x, position_y, position_z, rotation_y, scale
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                ON CONFLICT (id) DO NOTHING
                "#,
            )
            .bind(dec.id)
            .bind(owner_id)
            .bind(dec.island_id)
            .bind(&dec.asset_type)
            .bind(dec.position_x)
            .bind(dec.position_y)
            .bind(dec.position_z)
            .bind(dec.rotation_y)
            .bind(dec.scale)
            .execute(&mut *tx)
            .await?;
        }

        // Recompute enrollment totals
        sqlx::query(
            r#"
            UPDATE topic_enrollments
            SET total_xp = COALESCE((SELECT SUM(xp_earned) FROM user_level_progress WHERE user_id = $1 AND topic_id = $2), 0),
                total_score = COALESCE((SELECT SUM(best_score) FROM user_level_progress WHERE user_id = $1 AND topic_id = $2), 0),
                levels_completed = COALESCE((SELECT COUNT(*) FROM user_level_progress WHERE user_id = $1 AND topic_id = $2 AND completed = TRUE), 0)
            WHERE user_id = $1 AND topic_id = $2
            "#,
        )
        .bind(owner_id)
        .bind(isl.id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        migrated_islands += 1;
        println!("Migrated island '{}' -> topic {}", isl.name, isl.id);
    }

    // 3. Transform ALL existing topics, units, levels & enrollments in brainsprout to unified v2 format
    println!("Transforming all topics, units, and levels to unified v2 format...");

    let all_topics: Vec<(Uuid, String, String, String)> = sqlx::query_as(
        "SELECT id, title, biome, source_type FROM topics ORDER BY created_at ASC",
    )
    .fetch_all(&bs_pool)
    .await?;

    for (t_idx, (tid, title, current_biome, source_type)) in all_topics.iter().enumerate() {
        if *source_type != "imported" && *current_biome == "meadow" {
            let biomes = ["meadow", "autumn", "tropical", "alpine"];
            let suggested = pick_biome_for_topic_seed(title);
            let chosen = if suggested != "meadow" {
                suggested
            } else {
                biomes[t_idx % biomes.len()]
            };
            sqlx::query("UPDATE topics SET biome = $2 WHERE id = $1")
                .bind(tid)
                .bind(chosen)
                .execute(&bs_pool)
                .await?;
        }
    }

    // Assign building_type to units that still have default 'hut' on non-imported topics
    let units_to_assign: Vec<(Uuid, i32, String)> = sqlx::query_as(
        "SELECT u.id, u.order_index, t.biome
         FROM units u
         JOIN topics t ON t.id = u.topic_id
         WHERE u.building_type = 'hut' AND t.source_type <> 'imported'",
    )
    .fetch_all(&bs_pool)
    .await?;

    for (uid, u_order, biome) in units_to_assign {
        let btype = default_building_for_unit(&biome, u_order);
        sqlx::query("UPDATE units SET building_type = $2 WHERE id = $1")
            .bind(uid)
            .bind(btype)
            .execute(&bs_pool)
            .await?;
    }

    // Assign level difficulties & normalize all level content_json into structured blocks
    let all_levels: Vec<LevelRow> = sqlx::query_as("SELECT * FROM levels")
        .fetch_all(&bs_pool)
        .await?;

    let mut normalized_levels = 0usize;
    for lvl in all_levels {
        let diff = default_level_difficulty(lvl.order_index, &lvl.level_type);
        let next_content = lvl.content_json.and_then(|val| {
            serde_json::from_value::<LevelContentJson>(val).ok().map(|mut parsed| {
                normalize_level_content(&mut parsed);
                serde_json::to_value(parsed).unwrap_or_else(|_| json!({}))
            })
        });

        sqlx::query(
            "UPDATE levels
             SET difficulty = $2,
                 content_json = COALESCE($3, content_json)
             WHERE id = $1",
        )
        .bind(lvl.id)
        .bind(diff)
        .bind(next_content)
        .execute(&bs_pool)
        .await?;
        normalized_levels += 1;
    }

    // Backfill island rewards & unit island state for any already-completed BrainSprout enrollments
    let enrollments: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT e.user_id, e.topic_id, t.biome
         FROM topic_enrollments e
         JOIN topics t ON t.id = e.topic_id",
    )
    .fetch_all(&bs_pool)
    .await?;

    for (uid, tid, biome) in enrollments {
        let mut tx = bs_pool.begin().await?;
        ensure_user_island_initialized(&mut tx, uid, tid, &biome).await?;

        // Claim island rewards for any completed levels that haven't claimed yet
        let unclaimed: Vec<(Uuid, String)> = sqlx::query_as(
            "SELECT p.id, l.difficulty
             FROM user_level_progress p
             JOIN levels l ON l.id = p.level_id
             WHERE p.user_id = $1 AND p.topic_id = $2
               AND p.completed = TRUE AND p.island_reward_claimed = FALSE",
        )
        .bind(uid)
        .bind(tid)
        .fetch_all(&mut *tx)
        .await?;

        let mut add_w = 0i32;
        let mut add_s = 0i32;
        let mut add_sh = 0i32;
        for (pid, diff) in unclaimed {
            let (_, _, w, s, sh) = level_reward_for_difficulty(&diff);
            add_w += w;
            add_s += s;
            add_sh += sh;
            sqlx::query("UPDATE user_level_progress SET island_reward_claimed = TRUE WHERE id = $1")
                .bind(pid)
                .execute(&mut *tx)
                .await?;
        }
        if add_w > 0 || add_s > 0 || add_sh > 0 {
            sqlx::query(
                "UPDATE topic_enrollments
                 SET island_wood = island_wood + $3,
                     island_stone = island_stone + $4,
                     island_shields = island_shields + $5
                 WHERE user_id = $1 AND topic_id = $2",
            )
            .bind(uid)
            .bind(tid)
            .bind(add_w)
            .bind(add_s)
            .bind(add_sh)
            .execute(&mut *tx)
            .await?;
        }

        // Mark completed units as built in user_unit_island_state
        let completed_unit_ids: Vec<(Uuid,)> = sqlx::query_as(
            r#"
            SELECT u.id
            FROM units u
            WHERE u.topic_id = $2
              AND EXISTS (SELECT 1 FROM levels l WHERE l.unit_id = u.id)
              AND NOT EXISTS (
                  SELECT 1 FROM levels l
                  LEFT JOIN user_level_progress p ON p.level_id = l.id AND p.user_id = $1
                  WHERE l.unit_id = u.id AND COALESCE(p.completed, FALSE) = FALSE
              )
            "#,
        )
        .bind(uid)
        .bind(tid)
        .fetch_all(&mut *tx)
        .await?;

        for (unit_id,) in completed_unit_ids {
            sqlx::query(
                "UPDATE user_unit_island_state
                 SET mastery_level = GREATEST(mastery_level, 1),
                     last_reviewed_at = COALESCE(last_reviewed_at, NOW()),
                     next_review_at = COALESCE(next_review_at, NOW() + INTERVAL '1 day')
                 WHERE user_id = $1 AND unit_id = $2",
            )
            .bind(uid)
            .bind(unit_id)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
    }

    println!(
        "Migration complete! Migrated {migrated_islands} Braincove islands and normalized {normalized_levels} levels."
    );
    Ok(())
}
