-- Child-Friendly Learning Mechanics: Cozy Mode, Age Bands, Fog Freeze Shield, Weekly Consistency Streaks

ALTER TABLE users
    ADD COLUMN IF NOT EXISTS learner_age_band TEXT NOT NULL DEFAULT 'general'
        CHECK (learner_age_band IN ('ages_6_8', 'ages_9_11', 'ages_12_14', 'general')),
    ADD COLUMN IF NOT EXISTS practice_mode TEXT NOT NULL DEFAULT 'cozy'
        CHECK (practice_mode IN ('cozy', 'challenge')),
    ADD COLUMN IF NOT EXISTS weekly_streak_goal INTEGER NOT NULL DEFAULT 4
        CHECK (weekly_streak_goal BETWEEN 1 AND 7),
    ADD COLUMN IF NOT EXISTS streak_freezes_remaining INTEGER NOT NULL DEFAULT 1
        CHECK (streak_freezes_remaining >= 0);

ALTER TABLE topics
    ADD COLUMN IF NOT EXISTS age_band TEXT NOT NULL DEFAULT 'general'
        CHECK (age_band IN ('ages_6_8', 'ages_9_11', 'ages_12_14', 'general'));

ALTER TABLE topic_enrollments
    ADD COLUMN IF NOT EXISTS fog_shield_until TIMESTAMPTZ;

CREATE TABLE IF NOT EXISTS user_activity_days (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    activity_date DATE NOT NULL,
    xp_earned INTEGER NOT NULL DEFAULT 0,
    levels_completed INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (user_id, activity_date)
);

CREATE INDEX IF NOT EXISTS idx_user_activity_days_user_date
    ON user_activity_days(user_id, activity_date DESC);
