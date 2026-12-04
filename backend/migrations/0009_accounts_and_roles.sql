-- Multi-tenant Accounts, Roles, Invites, Parent-Student Links, and Mode Controls

CREATE TABLE IF NOT EXISTS accounts (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    ai_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    invites_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    allowed_game_mode TEXT NOT NULL DEFAULT 'both' CHECK (allowed_game_mode IN ('quest_path', 'island_mode', 'both')),
    student_library_access TEXT NOT NULL DEFAULT 'account_and_public' CHECK (student_library_access IN ('disabled', 'account_only', 'account_and_public')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed a Default Account for existing users and topics
INSERT INTO accounts (id, name, ai_enabled, invites_enabled, allowed_game_mode, student_library_access)
VALUES (
    '00000000-0000-0000-0000-000000000001',
    'Default Account',
    TRUE,
    TRUE,
    'both',
    'account_and_public'
)
ON CONFLICT (id) DO NOTHING;

ALTER TABLE users
    ADD COLUMN IF NOT EXISTS account_id UUID REFERENCES accounts(id) ON DELETE CASCADE,
    ADD COLUMN IF NOT EXISTS role TEXT NOT NULL DEFAULT 'student';

UPDATE users
SET account_id = '00000000-0000-0000-0000-000000000001'
WHERE account_id IS NULL;

-- Existing admins become account admins; existing non-admins become teachers so they retain authoring access
UPDATE users
SET role = CASE WHEN is_admin THEN 'admin' ELSE 'teacher' END;

ALTER TABLE users
    ALTER COLUMN account_id SET NOT NULL;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'users_role_check'
    ) THEN
        ALTER TABLE users
            ADD CONSTRAINT users_role_check CHECK (role IN ('admin', 'teacher', 'parent', 'student'));
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS idx_users_account_role ON users(account_id, role);

CREATE TABLE IF NOT EXISTS account_invites (
    id UUID PRIMARY KEY,
    account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    code TEXT UNIQUE NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('admin', 'teacher', 'parent', 'student')),
    created_by_user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    max_uses INTEGER,
    uses_count INTEGER NOT NULL DEFAULT 0,
    expires_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_account_invites_account ON account_invites(account_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_account_invites_code ON account_invites(code);

CREATE TABLE IF NOT EXISTS parent_student_links (
    id UUID PRIMARY KEY,
    account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    parent_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    student_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(parent_id, student_id)
);

CREATE INDEX IF NOT EXISTS idx_parent_student_links_account ON parent_student_links(account_id);
CREATE INDEX IF NOT EXISTS idx_parent_student_links_parent ON parent_student_links(parent_id);
CREATE INDEX IF NOT EXISTS idx_parent_student_links_student ON parent_student_links(student_id);

ALTER TABLE topics
    ADD COLUMN IF NOT EXISTS account_id UUID REFERENCES accounts(id) ON DELETE CASCADE,
    ADD COLUMN IF NOT EXISTS visibility TEXT NOT NULL DEFAULT 'private';

UPDATE topics t
SET account_id = COALESCE(
    (SELECT u.account_id FROM users u WHERE u.id = t.creator_id),
    '00000000-0000-0000-0000-000000000001'
)
WHERE t.account_id IS NULL;

UPDATE topics
SET visibility = CASE WHEN is_public THEN 'public' ELSE 'private' END;

ALTER TABLE topics
    ALTER COLUMN account_id SET NOT NULL;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'topics_visibility_check'
    ) THEN
        ALTER TABLE topics
            ADD CONSTRAINT topics_visibility_check CHECK (visibility IN ('private', 'account', 'public'));
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS idx_topics_account_visibility ON topics(account_id, visibility, published_at DESC);

-- Allow 'assigned' role on topic_enrollments and track who assigned it
ALTER TABLE topic_enrollments
    DROP CONSTRAINT IF EXISTS topic_enrollments_role_check;

ALTER TABLE topic_enrollments
    ADD CONSTRAINT topic_enrollments_role_check CHECK (role IN ('owner', 'shared', 'assigned'));

ALTER TABLE topic_enrollments
    ADD COLUMN IF NOT EXISTS assigned_by_user_id UUID REFERENCES users(id) ON DELETE SET NULL;
