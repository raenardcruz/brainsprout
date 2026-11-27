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

pub fn compute_streak(
    current_streak: i32,
    longest_streak: i32,
    last_active: Option<NaiveDate>,
    today: NaiveDate,
) -> (i32, i32) {
    let new_current = match last_active {
        Some(prev) if prev == today => current_streak.max(1),
        Some(prev) if prev.succ_opt() == Some(today) => current_streak + 1,
        _ => 1,
    };
    let new_longest = longest_streak.max(new_current);
    (new_current, new_longest)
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
