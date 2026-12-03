use std::f32::consts::TAU;

use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    error::AppError,
    models::island::{IslandDecorDto, UserUnitIslandStateRow},
};

pub const ALLOWED_BIOMES: &[&str] = &["meadow", "autumn", "tropical", "alpine"];

pub const ALLOWED_BUILDING_TYPES: &[&str] = &[
    "hut",
    "workshop",
    "library",
    "villa",
    "mill",
    "lighthouse",
    "citadel",
    "watchtower",
    "lantern_arch",
    "gazebo",
    "fountain",
    "forge",
    "wharf",
    "keep",
    "plaza",
    "courtyard",
    "glacier",
    "lodge",
    "summit",
    "observatory",
    "greenhouse",
    "pagoda",
    "clocktower",
    "atelier",
];

pub const ALLOWED_DECOR_ASSETS: &[&str] = &[
    "tree_meadow",
    "tree_autumn",
    "tree_tropical",
    "tree_alpine",
    "bush_flowers",
    "stepping_stone",
    "pond_rocks",
    "coral_rocks",
    "lily_pad",
    "harbor_lamp",
    "beach_umbrella",
    "cargo_crates",
    "glacier_crystal",
    "wooden_bridge",
    // Roads & plazas
    "road_straight",
    "road_curve",
    "road_t_junction",
    "road_crossroad",
    "road_plaza",
    // Bodies of water
    "water_pond",
    "water_lake",
    "water_stream_straight",
    "water_stream_curve",
    "water_waterfall_pool",
    // Concrete stairs
    "concrete_stairs",
    "concrete_stairs_short",
];

pub fn normalize_biome(raw: Option<&str>) -> String {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("autumn") => "autumn".to_string(),
        Some("tropical") => "tropical".to_string(),
        Some("alpine") => "alpine".to_string(),
        _ => "meadow".to_string(),
    }
}

pub fn pick_biome_for_topic_seed(title: &str) -> &'static str {
    let lower = title.to_ascii_lowercase();
    if lower.contains("tropical") || lower.contains("ocean") || lower.contains("sea") || lower.contains("spanish") || lower.contains("travel") {
        "tropical"
    } else if lower.contains("rust") || lower.contains("systems") || lower.contains("snow") || lower.contains("math") || lower.contains("quantum") || lower.contains("policy") {
        "alpine"
    } else if lower.contains("finance") || lower.contains("history") || lower.contains("art") || lower.contains("japan") || lower.contains("craft") {
        "autumn"
    } else {
        "meadow"
    }
}

pub fn default_building_for_unit(biome: &str, order_index: i32) -> &'static str {
    let idx = (order_index.max(1) - 1) as usize;
    match biome {
        "autumn" => ["hut", "workshop", "library", "observatory", "citadel"][idx % 5],
        "tropical" => ["villa", "greenhouse", "pagoda", "lighthouse", "courtyard"][idx % 5],
        "alpine" => ["lodge", "forge", "watchtower", "clocktower", "summit"][idx % 5],
        _ => ["hut", "atelier", "workshop", "library", "citadel"][idx % 5],
    }
}

pub fn default_level_difficulty(order_index: i32, level_type: &str) -> &'static str {
    if level_type == "boss_review" || order_index >= 4 {
        "hard"
    } else if level_type == "practice" || order_index == 3 {
        "medium"
    } else {
        "easy"
    }
}

fn biome_tree_asset(biome: &str) -> &'static str {
    match biome {
        "autumn" => "tree_autumn",
        "tropical" => "tree_tropical",
        "alpine" => "tree_alpine",
        _ => "tree_meadow",
    }
}

fn biome_accent_assets(biome: &str) -> &'static [&'static str] {
    match biome {
        "autumn" => &["harbor_lamp", "stepping_stone", "cargo_crates", "pond_rocks"],
        "tropical" => &["beach_umbrella", "coral_rocks", "stepping_stone", "bush_flowers"],
        "alpine" => &["glacier_crystal", "pond_rocks", "stepping_stone"],
        _ => &["bush_flowers", "stepping_stone", "pond_rocks"],
    }
}

pub fn is_valid_turf_spot(biome: &str, x: f32, z: f32) -> bool {
    let norm_r = (x / 5.7).powi(2) + (z / 5.1).powi(2);
    if norm_r > 1.0 {
        return false;
    }
    if z < -2.3 && x.abs() < 3.2 {
        return false;
    }

    match biome {
        "meadow" => {
            if ((x + 3.8).powi(2) + (z - 2.6).powi(2)).sqrt() < 1.85 {
                return false;
            }
            if ((x + 4.0).powi(2) + (z + 2.8).powi(2)).sqrt() < 1.9 {
                return false;
            }
        }
        "autumn" => {
            if ((x - 7.44).powi(2) + (z - 3.14).powi(2)).sqrt() < 2.5 {
                return false;
            }
        }
        "tropical" => {
            if ((x - 4.1).powi(2) + (z - 3.4).powi(2)).sqrt() < 2.4 {
                return false;
            }
        }
        "alpine" => {
            if z > -0.5 && x.abs() < 1.25 {
                return false;
            }
        }
        _ => {}
    }

    true
}

pub fn pick_open_archipelago_spot(existing: &[(f32, f32)]) -> (f32, f32) {
    if existing.is_empty() {
        return (0.0, 2.0);
    }
    const MIN_ISLAND_SPACING: f32 = 13.5;
    let candidates: [(f32, f32); 14] = [
        (14.0, -2.5),
        (-14.0, 2.0),
        (2.5, -14.2),
        (-3.0, 14.2),
        (13.2, 12.2),
        (-13.2, -12.2),
        (16.0, -14.5),
        (-16.0, 14.5),
        (27.0, 2.0),
        (-27.0, -2.0),
        (0.0, -27.5),
        (0.0, 27.5),
        (24.0, -19.0),
        (-24.0, 19.0),
    ];

    for (cx, cz) in candidates {
        let clear = existing
            .iter()
            .all(|(ex, ez)| ((ex - cx).powi(2) + (ez - cz).powi(2)).sqrt() >= MIN_ISLAND_SPACING);
        if clear {
            return (cx, cz);
        }
    }

    let mut step = existing.len() as f32;
    loop {
        let angle = step * 2.39996;
        let radius = 14.5 + step * 2.5;
        let cx = angle.cos() * radius;
        let cz = angle.sin() * radius;
        let clear = existing
            .iter()
            .all(|(ex, ez)| ((ex - cx).powi(2) + (ez - cz).powi(2)).sqrt() >= MIN_ISLAND_SPACING);
        if clear {
            return (cx, cz);
        }
        step += 1.0;
    }
}

pub fn random_unit_house_positions(biome: &str, count: usize) -> Vec<(f32, f32, f32)> {
    let mut rng = StdRng::from_entropy();
    let ground_y = if biome == "alpine" { 0.32_f32 } else { 0.31_f32 };
    let rear_ridge = match biome {
        "autumn" => (
            rng.gen_range(-0.35_f32..0.35_f32),
            1.35_f32,
            -4.0_f32 + rng.gen_range(-0.25_f32..0.25_f32),
        ),
        "tropical" => (
            rng.gen_range(-0.35_f32..0.35_f32),
            1.09_f32,
            -3.6_f32 + rng.gen_range(-0.25_f32..0.25_f32),
        ),
        "alpine" => (
            rng.gen_range(-0.35_f32..0.35_f32),
            1.44_f32,
            -3.9_f32 + rng.gen_range(-0.25_f32..0.25_f32),
        ),
        _ => (
            0.1 + rng.gen_range(-0.35_f32..0.35_f32),
            1.43_f32,
            -4.1_f32 + rng.gen_range(-0.25_f32..0.25_f32),
        ),
    };

    let mut placed: Vec<(f32, f32, f32)> = Vec::with_capacity(count);
    let use_hilltop = count >= 3 && rng.gen_bool(0.7);
    let hilltop_slot = if use_hilltop {
        Some(rng.gen_range(0..count))
    } else {
        None
    };

    let mut fallback_ring: Vec<(f32, f32)> = vec![
        (-3.6, -0.6),
        (-1.8, 2.5),
        (1.6, 2.7),
        (3.8, -0.4),
        (-3.2, 2.2),
        (3.2, -2.5),
        (-0.2, 0.8),
        (2.4, 1.2),
        (-2.4, -2.2),
        (0.8, -1.2),
    ];
    fallback_ring.shuffle(&mut rng);

    for idx in 0..count {
        if hilltop_slot == Some(idx) {
            placed.push(rear_ridge);
            continue;
        }

        let mut picked: Option<(f32, f32, f32)> = None;
        for _ in 0..80 {
            let angle = rng.gen_range(0.0..TAU);
            let radial = rng.gen_range(0.08_f32..0.82_f32).sqrt();
            let x = angle.cos() * 5.0 * radial;
            let z = angle.sin() * 4.4 * radial;

            if !is_valid_turf_spot(biome, x, z) {
                continue;
            }
            let too_close = placed
                .iter()
                .any(|(px, _, pz)| ((px - x).powi(2) + (pz - z).powi(2)).sqrt() < 2.65);
            if !too_close {
                picked = Some((x, ground_y, z));
                break;
            }
        }

        if let Some(spot) = picked {
            placed.push(spot);
        } else {
            let fb = fallback_ring
                .iter()
                .copied()
                .find(|(fx, fz)| {
                    is_valid_turf_spot(biome, *fx, *fz)
                        && !placed
                            .iter()
                            .any(|(px, _, pz)| ((px - fx).powi(2) + (pz - fz).powi(2)).sqrt() < 2.2)
                })
                .unwrap_or(((-2.5 + idx as f32 * 1.4).clamp(-4.5, 4.5), 1.4));
            placed.push((fb.0, ground_y, fb.1));
        }
    }

    placed
}

pub fn pick_open_island_spot(existing: &[(f32, f32)]) -> (f32, f32, f32) {
    let candidates: [(f32, f32); 18] = [
        (-2.2, 1.8),
        (2.3, 1.8),
        (-1.2, 2.7),
        (1.6, 2.5),
        (-3.2, 0.9),
        (3.3, 0.9),
        (-2.8, -1.7),
        (2.8, -1.7),
        (0.0, 2.9),
        (-3.5, -0.4),
        (3.5, -0.3),
        (-0.2, 0.5),
        (1.3, 0.4),
        (-1.5, 0.5),
        (-3.4, 2.0),
        (3.2, 2.1),
        (-2.4, -2.5),
        (2.4, -2.5),
    ];

    for (cx, cz) in candidates {
        if cz < -2.0 && cx.abs() < 2.2 {
            continue;
        }
        let too_close = existing
            .iter()
            .any(|(ex, ez)| ((ex - cx).powi(2) + (ez - cz).powi(2)).sqrt() < 1.3);
        if !too_close {
            return (cx, 0.31, cz);
        }
    }

    let idx = existing.len() as f32;
    let angle = idx * 2.39996;
    let radius = 2.4 + (idx * 0.2).min(1.6);
    (angle.cos() * radius, 0.31, angle.sin() * radius)
}

pub async fn seed_random_decor_for_island(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    topic_id: Uuid,
    biome: &str,
    occupied_units: &[(f32, f32)],
) -> Result<Vec<IslandDecorDto>, sqlx::Error> {
    let mut rng = StdRng::from_entropy();
    let ground_y = if biome == "alpine" { 0.32_f32 } else { 0.31_f32 };
    let tree_asset = biome_tree_asset(biome);
    let accents = biome_accent_assets(biome);

    let mut placed_coords: Vec<(f32, f32)> = occupied_units.to_vec();
    let mut inserted = Vec::new();

    let tree_count = rng.gen_range(9..=12);
    for _ in 0..tree_count {
        for _attempt in 0..45 {
            let angle = rng.gen_range(0.0..TAU);
            let radial = rng.gen_range(0.48_f32..0.96_f32).sqrt();
            let x = angle.cos() * 5.6 * radial;
            let z = angle.sin() * 5.0 * radial;

            if !is_valid_turf_spot(biome, x, z) {
                continue;
            }
            let too_close_unit = occupied_units
                .iter()
                .any(|(ux, uz)| ((ux - x).powi(2) + (uz - z).powi(2)).sqrt() < 1.65);
            if too_close_unit {
                continue;
            }
            let too_close_other = placed_coords
                .iter()
                .any(|(ox, oz)| ((ox - x).powi(2) + (oz - z).powi(2)).sqrt() < 1.15);
            if too_close_other {
                continue;
            }

            let id = Uuid::new_v4();
            let rot_y = rng.gen_range(0.0..TAU);
            let scale = rng.gen_range(0.84_f32..1.18_f32);

            let row = sqlx::query_as::<_, IslandDecorDto>(
                "INSERT INTO user_island_decor (id, user_id, topic_id, asset_type, position_x, position_y, position_z, rotation_y, scale)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                 RETURNING id, topic_id, asset_type, position_x, position_y, position_z, rotation_y, scale",
            )
            .bind(id)
            .bind(user_id)
            .bind(topic_id)
            .bind(tree_asset)
            .bind(x)
            .bind(ground_y)
            .bind(z)
            .bind(rot_y)
            .bind(scale)
            .fetch_one(&mut **tx)
            .await?;

            placed_coords.push((x, z));
            inserted.push(row);
            break;
        }
    }

    let accent_count = rng.gen_range(4..=6);
    for _ in 0..accent_count {
        let Some(&asset) = accents.choose(&mut rng) else {
            continue;
        };
        for _attempt in 0..40 {
            let angle = rng.gen_range(0.0..TAU);
            let radial = rng.gen_range(0.22_f32..0.88_f32).sqrt();
            let x = angle.cos() * 5.2 * radial;
            let z = angle.sin() * 4.6 * radial;

            if !is_valid_turf_spot(biome, x, z) {
                continue;
            }
            let too_close_unit = occupied_units
                .iter()
                .any(|(ux, uz)| ((ux - x).powi(2) + (uz - z).powi(2)).sqrt() < 1.35);
            if too_close_unit {
                continue;
            }
            let too_close_other = placed_coords
                .iter()
                .any(|(ox, oz)| ((ox - x).powi(2) + (oz - z).powi(2)).sqrt() < 0.85);
            if too_close_other {
                continue;
            }

            let id = Uuid::new_v4();
            let rot_y = rng.gen_range(0.0..TAU);
            let scale = match asset {
                "bush_flowers" => rng.gen_range(0.74_f32..0.95_f32),
                "pond_rocks" | "coral_rocks" => rng.gen_range(0.78_f32..1.05_f32),
                "stepping_stone" => rng.gen_range(0.88_f32..1.10_f32),
                _ => rng.gen_range(0.88_f32..1.04_f32),
            };

            let row = sqlx::query_as::<_, IslandDecorDto>(
                "INSERT INTO user_island_decor (id, user_id, topic_id, asset_type, position_x, position_y, position_z, rotation_y, scale)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                 RETURNING id, topic_id, asset_type, position_x, position_y, position_z, rotation_y, scale",
            )
            .bind(id)
            .bind(user_id)
            .bind(topic_id)
            .bind(asset)
            .bind(x)
            .bind(ground_y)
            .bind(z)
            .bind(rot_y)
            .bind(scale)
            .fetch_one(&mut **tx)
            .await?;

            placed_coords.push((x, z));
            inserted.push(row);
            break;
        }
    }

    sqlx::query(
        "UPDATE topic_enrollments SET decor_initialized = TRUE WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(user_id)
    .bind(topic_id)
    .execute(&mut **tx)
    .await?;

    Ok(inserted)
}

/// Ensures an enrolled topic has archipelago coordinates, per-unit 3D positions,
/// and initial nature decor initialized for this user.
pub async fn ensure_user_island_initialized(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    topic_id: Uuid,
    biome: &str,
) -> Result<(), AppError> {
    let enrollment: Option<(Option<f32>, Option<f32>, bool)> = sqlx::query_as(
        "SELECT island_pos_x, island_pos_z, decor_initialized
         FROM topic_enrollments
         WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(user_id)
    .bind(topic_id)
    .fetch_optional(&mut **tx)
    .await?;

    let Some((pos_x, pos_z, decor_init)) = enrollment else {
        return Ok(());
    };

    if pos_x.is_none() || pos_z.is_none() {
        let existing_coords: Vec<(f32, f32)> = sqlx::query_as(
            "SELECT island_pos_x, island_pos_z
             FROM topic_enrollments
             WHERE user_id = $1 AND island_pos_x IS NOT NULL AND island_pos_z IS NOT NULL",
        )
        .bind(user_id)
        .fetch_all(&mut **tx)
        .await?;

        let max_sort: i32 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(island_sort_order), 0) FROM topic_enrollments WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_one(&mut **tx)
        .await?;

        let (nx, nz) = pick_open_archipelago_spot(&existing_coords);
        sqlx::query(
            "UPDATE topic_enrollments
             SET island_pos_x = $3, island_pos_z = $4, island_sort_order = $5
             WHERE user_id = $1 AND topic_id = $2",
        )
        .bind(user_id)
        .bind(topic_id)
        .bind(nx)
        .bind(nz)
        .bind(max_sort + 1)
        .execute(&mut **tx)
        .await?;
    }

    let unit_ids: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM units WHERE topic_id = $1 ORDER BY order_index ASC",
    )
    .bind(topic_id)
    .fetch_all(&mut **tx)
    .await?;

    let existing_states: Vec<UserUnitIslandStateRow> = sqlx::query_as(
        "SELECT * FROM user_unit_island_state WHERE user_id = $1 AND topic_id = $2",
    )
    .bind(user_id)
    .bind(topic_id)
    .fetch_all(&mut **tx)
    .await?;

    let missing_units: Vec<Uuid> = unit_ids
        .iter()
        .map(|(id,)| *id)
        .filter(|uid| !existing_states.iter().any(|s| s.unit_id == *uid))
        .collect();

    if !missing_units.is_empty() {
        let spots = random_unit_house_positions(biome, unit_ids.len().max(missing_units.len()));
        for (i, uid) in missing_units.iter().enumerate() {
            let (ux, uy, uz) = spots[(existing_states.len() + i) % spots.len()];
            sqlx::query(
                "INSERT INTO user_unit_island_state (
                    id, user_id, topic_id, unit_id, position_x, position_y, position_z
                 )
                 VALUES ($1, $2, $3, $4, $5, $6, $7)
                 ON CONFLICT (user_id, unit_id) DO NOTHING",
            )
            .bind(Uuid::new_v4())
            .bind(user_id)
            .bind(topic_id)
            .bind(uid)
            .bind(ux)
            .bind(uy)
            .bind(uz)
            .execute(&mut **tx)
            .await?;
        }
    }

    if !decor_init {
        let occupied: Vec<(f32, f32)> = sqlx::query_as(
            "SELECT position_x, position_z
             FROM user_unit_island_state
             WHERE user_id = $1 AND topic_id = $2",
        )
        .bind(user_id)
        .bind(topic_id)
        .fetch_all(&mut **tx)
        .await?;

        seed_random_decor_for_island(tx, user_id, topic_id, biome, &occupied).await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{pick_open_archipelago_spot, ALLOWED_DECOR_ASSETS};

    #[test]
    fn allows_roads_water_and_concrete_stairs() {
        for asset in [
            "road_straight",
            "road_curve",
            "road_t_junction",
            "road_crossroad",
            "road_plaza",
            "water_pond",
            "water_lake",
            "water_stream_straight",
            "water_stream_curve",
            "water_waterfall_pool",
            "concrete_stairs",
            "concrete_stairs_short",
        ] {
            assert!(
                ALLOWED_DECOR_ASSETS.contains(&asset),
                "Missing expected landscape asset '{}' in ALLOWED_DECOR_ASSETS",
                asset
            );
        }
    }

    #[test]
    fn archipelago_layout_is_compact_and_non_overlapping() {
        let mut placed = Vec::new();
        for _ in 0..8 {
            let next = pick_open_archipelago_spot(&placed);
            for (px, pz) in &placed {
                let dist = ((px - next.0).powi(2) + (pz - next.1).powi(2)).sqrt();
                assert!(dist >= 13.0, "Expected spacing >= 13.0, got {dist}");
            }
            let radius = (next.0.powi(2) + next.1.powi(2)).sqrt();
            assert!(radius <= 28.0, "Expected compact radius <= 28.0, got {radius}");
            placed.push(next);
        }
    }
}
