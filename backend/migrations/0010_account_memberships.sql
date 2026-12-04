-- Support one user/email belonging to multiple accounts with per-account roles

CREATE TABLE IF NOT EXISTS account_memberships (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    role TEXT NOT NULL CHECK (role IN ('admin', 'teacher', 'parent', 'student')),
    ai_approved BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, account_id)
);

CREATE INDEX IF NOT EXISTS idx_account_memberships_user ON account_memberships(user_id, created_at ASC);
CREATE INDEX IF NOT EXISTS idx_account_memberships_account ON account_memberships(account_id, role);

-- Backfill existing users into account_memberships for their current account_id
INSERT INTO account_memberships (id, user_id, account_id, role, ai_approved, created_at)
SELECT
    md5(u.id::text || ':' || u.account_id::text)::uuid,
    u.id,
    u.account_id,
    u.role,
    u.ai_approved,
    u.created_at
FROM users u
ON CONFLICT (user_id, account_id) DO NOTHING;
