use chrono::{DateTime, Duration, NaiveDate, Utc};

pub fn calculate_level_rewards(base_xp: i32, accuracy: f32, max_combo: i32) -> (i32, i32, i32) {
    let clamped_acc = accuracy.clamp(0.0, 1.0);
    let stars = if clamped_acc >= 0.90 {
        3
    } else if clamped_acc >= 0.70 {
        2
    } else {
        1
    };

    let acc_bonus = (base_xp as f32 * 0.5 * clamped_acc).round() as i32;
    let combo_bonus = (max_combo.min(10)) * 2;
    let xp_earned = (base_xp + acc_bonus + combo_bonus).max(10);
    let score_earned = ((clamped_acc * 100.0).round() as i32 * 10) + (max_combo * 25);

    (xp_earned, score_earned, stars)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreakOutcome {
    pub current_streak: i32,
    pub longest_streak: i32,
    pub freezes_remaining: i32,
    pub freeze_used: bool,
}

/// Computes daily streak with an automatic Streak Freeze grace day:
/// - Same day: preserves streak.
/// - Consecutive day: increments streak.
/// - Exactly 1 missed day (`gap == 2`) with `freezes_remaining > 0`: spends 1 freeze and preserves/increments streak.
/// - Longer gap or no freezes left: resets streak to 1.
pub fn compute_streak_with_grace(
    current_streak: i32,
    longest_streak: i32,
    last_active: Option<NaiveDate>,
    today: NaiveDate,
    freezes_remaining: i32,
) -> StreakOutcome {
    let freezes = freezes_remaining.max(0);
    let (new_current, next_freezes, freeze_used) = match last_active {
        Some(prev) if prev == today => (current_streak.max(1), freezes, false),
        Some(prev) => {
            let gap_days = (today - prev).num_days();
            if gap_days == 1 {
                (current_streak.max(0) + 1, freezes, false)
            } else if gap_days == 2 && freezes > 0 {
                (current_streak.max(0) + 1, freezes - 1, true)
            } else {
                (1, freezes, false)
            }
        }
        None => (1, freezes, false),
    };
    let new_longest = longest_streak.max(new_current);
    StreakOutcome {
        current_streak: new_current,
        longest_streak: new_longest,
        freezes_remaining: next_freezes,
        freeze_used,
    }
}

pub fn compute_streak(
    current_streak: i32,
    longest_streak: i32,
    last_active: Option<NaiveDate>,
    today: NaiveDate,
) -> (i32, i32) {
    let outcome = compute_streak_with_grace(current_streak, longest_streak, last_active, today, 0);
    (outcome.current_streak, outcome.longest_streak)
}

pub fn next_sm2_schedule(
    current_interval: i32,
    current_ease: f32,
    times_reviewed: i32,
    was_correct: bool,
    now: DateTime<Utc>,
) -> (i32, f32, DateTime<Utc>) {
    if !was_correct {
        let next_ease = (current_ease - 0.2).max(1.3);
        let next_at = now + Duration::hours(12);
        return (1, next_ease, next_at);
    }

    let next_interval = match times_reviewed {
        0 => 1,
        1 => 3,
        2 => 7,
        _ => ((current_interval as f32) * current_ease).round().max(1.0) as i32,
    }
    .min(60);

    let next_ease = (current_ease + 0.1).min(2.8);
    let next_at = now + Duration::days(next_interval as i64);
    (next_interval, next_ease, next_at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reward_stars_and_xp_scale() {
        let (xp3, score3, stars3) = calculate_level_rewards(20, 0.95, 5);
        assert_eq!(stars3, 3);
        assert!(xp3 >= 35);
        assert!(score3 > 950);

        let (_, _, stars2) = calculate_level_rewards(20, 0.75, 2);
        assert_eq!(stars2, 2);

        let (_, _, stars1) = calculate_level_rewards(20, 0.50, 0);
        assert_eq!(stars1, 1);
    }

    #[test]
    fn streak_increments_and_resets() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 27).unwrap();
        let yesterday = NaiveDate::from_ymd_opt(2026, 11, 26).unwrap();
        let two_days_ago = NaiveDate::from_ymd_opt(2026, 11, 25).unwrap();

        assert_eq!(compute_streak(3, 5, Some(today), today), (3, 5));
        assert_eq!(compute_streak(3, 3, Some(yesterday), today), (4, 4));
        assert_eq!(compute_streak(4, 10, Some(two_days_ago), today), (1, 10));
        assert_eq!(compute_streak(0, 0, None, today), (1, 1));
    }

    #[test]
    fn streak_grace_auto_uses_freeze_on_single_missed_day() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 27).unwrap();
        let two_days_ago = NaiveDate::from_ymd_opt(2026, 11, 25).unwrap();

        let outcome = compute_streak_with_grace(5, 5, Some(two_days_ago), today, 1);
        assert_eq!(outcome.current_streak, 6);
        assert_eq!(outcome.longest_streak, 6);
        assert_eq!(outcome.freezes_remaining, 0);
        assert!(outcome.freeze_used);
    }

    #[test]
    fn streak_grace_resets_without_freeze_or_long_gap() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 27).unwrap();
        let two_days_ago = NaiveDate::from_ymd_opt(2026, 11, 25).unwrap();
        let four_days_ago = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();

        let no_freeze = compute_streak_with_grace(5, 8, Some(two_days_ago), today, 0);
        assert_eq!(no_freeze.current_streak, 1);
        assert_eq!(no_freeze.longest_streak, 8);
        assert!(!no_freeze.freeze_used);

        let long_gap = compute_streak_with_grace(5, 8, Some(four_days_ago), today, 2);
        assert_eq!(long_gap.current_streak, 1);
        assert_eq!(long_gap.freezes_remaining, 2);
        assert!(!long_gap.freeze_used);
    }

    #[test]
    fn sm2_schedule_progresses_and_resets() {
        let now = Utc::now();
        let (int1, ease1, _) = next_sm2_schedule(1, 2.5, 0, true, now);
        assert_eq!(int1, 1);
        assert!(ease1 >= 2.5);

        let (int2, _, _) = next_sm2_schedule(1, 2.5, 1, true, now);
        assert_eq!(int2, 3);

        let (int3, _, _) = next_sm2_schedule(3, 2.5, 2, true, now);
        assert_eq!(int3, 7);

        let (int_fail, ease_fail, _) = next_sm2_schedule(7, 2.5, 3, false, now);
        assert_eq!(int_fail, 1);
        assert!(ease_fail < 2.5);
    }
}
