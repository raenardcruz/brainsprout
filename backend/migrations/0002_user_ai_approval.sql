ALTER TABLE users
    ADD COLUMN IF NOT EXISTS ai_approved BOOLEAN NOT NULL DEFAULT FALSE;

-- Admins always have AI generation and AI chat enabled.
UPDATE users SET ai_approved = TRUE WHERE is_admin = TRUE;
