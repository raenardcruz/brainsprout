use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FogStatus {
    pub is_foggy: bool,
    pub fog_intensity: f32,
    pub overdue_hours: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewOutcome {
    pub passed: bool,
    pub score_percent: i32,
    pub new_mastery: i32,
    pub next_interval_days: Option<i64>,
    pub wood_reward: i32,
    pub stone_reward: i32,
    pub xp_reward: i32,
    pub new_streak: i32,
}

/// Computes dynamic Fog of Forgetting presence and intensity for a mastered unit building.
/// When an island has an active `fog_shield_until` (> `now`), Fog is paused without skipping
/// the underlying spaced-repetition `next_review_at` schedule.
pub fn compute_fog(
    status: &str,
    next_review_at: Option<DateTime<Utc>>,
    fog_shield_until: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> FogStatus {
    let shield_active = fog_shield_until.map(|until| until > now).unwrap_or(false);
    if status != "built" || shield_active {
        return FogStatus {
            is_foggy: false,
            fog_intensity: 0.0,
            overdue_hours: 0.0,
        };
    }

    match next_review_at {
        Some(due) if due < now => {
            let overdue_secs = (now - due).num_seconds().max(0) as f32;
            let overdue_hours = overdue_secs / 3600.0;
            let ratio = (overdue_hours / 72.0).clamp(0.0, 1.0);
            let fog_intensity = 0.35 + 0.65 * ratio;
            FogStatus {
                is_foggy: true,
                fog_intensity,
                overdue_hours,
            }
        }
        _ => FogStatus {
            is_foggy: false,
            fog_intensity: 0.0,
            overdue_hours: 0.0,
        },
    }
}

/// Spaced repetition review intervals in days for mastery levels 1..=5.
pub fn spaced_interval_days(mastery_level: i32) -> i64 {
    match mastery_level {
        i32::MIN..=1 => 1,
        2 => 3,
        3 => 7,
        4 => 14,
        5..=i32::MAX => 30,
    }
}

/// Returns `(reward_type, reward_amount, wood, stone, shields)` for a level difficulty.
/// - `easy`   -> Wood (+30)
/// - `medium` -> Stone (+25)
/// - `hard`   -> Shield (+1)
pub fn level_reward_for_difficulty(difficulty: &str) -> (&'static str, i32, i32, i32, i32) {
    match difficulty.trim().to_ascii_lowercase().as_str() {
        "medium" => ("stone", 25, 0, 25, 0),
        "hard" => ("shield", 1, 0, 0, 1),
        _ => ("wood", 30, 30, 0, 0),
    }
}

pub fn upgrade_cost_for_next_level(current_level: i32) -> Option<(i32, i32)> {
    match current_level {
        0 => Some((15, 10)),
        1 => Some((30, 25)),
        2 => Some((50, 40)),
        _ => None,
    }
}

/// Evaluates review answers against the 70% pass threshold and computes
/// mastery progression, per-island resource rewards, XP, and review streak.
pub fn evaluate_review(
    correct_count: usize,
    total_count: usize,
    current_mastery: i32,
    current_streak: i32,
) -> ReviewOutcome {
    if total_count == 0 {
        return ReviewOutcome {
            passed: false,
            score_percent: 0,
            new_mastery: current_mastery,
            next_interval_days: None,
            wood_reward: 0,
            stone_reward: 0,
            xp_reward: 0,
            new_streak: 0,
        };
    }

    let passed = correct_count * 10 >= total_count * 7;
    let score_percent = ((correct_count * 100) as f64 / (total_count as f64)).round() as i32;

    if passed {
        let new_mastery = (current_mastery + 1).min(5);
        let next_interval_days = Some(spaced_interval_days(new_mastery));
        let new_streak = current_streak.max(0) + 1;

        ReviewOutcome {
            passed: true,
            score_percent,
            new_mastery,
            next_interval_days,
            wood_reward: 10,
            stone_reward: 5,
            xp_reward: 15,
            new_streak,
        }
    } else {
        let new_mastery = (current_mastery - 1).max(0);
        ReviewOutcome {
            passed: false,
            score_percent,
            new_mastery,
            next_interval_days: None,
            wood_reward: 0,
            stone_reward: 0,
            xp_reward: 0,
            new_streak: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn fog_boundaries_and_scaling() {
        let now = Utc::now();
        let at_due = compute_fog("built", Some(now), None, now);
        assert!(!at_due.is_foggy);

        let just_due = compute_fog("built", Some(now - Duration::seconds(1)), None, now);
        assert!(just_due.is_foggy);
        assert!((just_due.fog_intensity - 0.35).abs() < 0.001);

        let full_overdue = compute_fog("built", Some(now - Duration::hours(72)), None, now);
        assert!(full_overdue.is_foggy);
        assert!((full_overdue.fog_intensity - 1.0).abs() < 0.0001);

        let ready = compute_fog("ready", Some(now - Duration::hours(48)), None, now);
        assert!(!ready.is_foggy);
    }

    #[test]
    fn fog_shield_pauses_fog_without_skipping_review() {
        let now = Utc::now();
        let overdue_review = Some(now - Duration::hours(36));
        let shield_until = Some(now + Duration::hours(24));

        // While shield is active, fog is paused
        let paused = compute_fog("built", overdue_review, shield_until, now);
        assert!(!paused.is_foggy);
        assert_eq!(paused.fog_intensity, 0.0);

        // Once shield expires, the untouched next_review_at causes fog to resume
        let after_expiry = now + Duration::hours(25);
        let resumed = compute_fog("built", overdue_review, shield_until, after_expiry);
        assert!(resumed.is_foggy);
        assert!(resumed.overdue_hours >= 60.0);
    }

    #[test]
    fn difficulty_rewards_map_correctly() {
        assert_eq!(level_reward_for_difficulty("easy"), ("wood", 30, 30, 0, 0));
        assert_eq!(level_reward_for_difficulty("medium"), ("stone", 25, 0, 25, 0));
        assert_eq!(level_reward_for_difficulty("hard"), ("shield", 1, 0, 0, 1));
    }
}
