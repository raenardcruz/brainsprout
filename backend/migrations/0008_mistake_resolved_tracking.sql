ALTER TABLE user_mistake_reviews
    ADD COLUMN IF NOT EXISTS resolved BOOLEAN NOT NULL DEFAULT FALSE;

-- Backfill existing rows already reviewed & scheduled in the future, or from levels mastered at 100% accuracy
UPDATE user_mistake_reviews m
SET resolved = TRUE
WHERE (m.times_reviewed > 0 AND m.next_review_at > NOW())
   OR EXISTS (
       SELECT 1 FROM user_level_progress p
       WHERE p.user_id = m.user_id
         AND p.level_id = m.level_id
         AND p.completed = TRUE
         AND p.best_accuracy >= 0.999
   );

CREATE INDEX IF NOT EXISTS idx_mistakes_unresolved
    ON user_mistake_reviews(user_id, resolved, times_missed DESC);
