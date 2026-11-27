-- BrainSprout Initial Schema
-- Note: UUIDs are generated in Rust so existing Postgres instances do not require superuser extension privileges.

CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY,
    username TEXT UNIQUE NOT NULL,
    email TEXT UNIQUE NOT NULL,
    display_name TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    is_admin BOOLEAN NOT NULL DEFAULT FALSE,
    total_xp INTEGER NOT NULL DEFAULT 0,
    current_streak INTEGER NOT NULL DEFAULT 0,
    longest_streak INTEGER NOT NULL DEFAULT 0,
    last_active_date DATE,
    hearts INTEGER NOT NULL DEFAULT 5,
    daily_xp_goal INTEGER NOT NULL DEFAULT 50,
    sound_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    sound_volume REAL NOT NULL DEFAULT 0.7,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS ai_models (
    id UUID PRIMARY KEY,
    model_id TEXT UNIQUE NOT NULL,
    display_name TEXT NOT NULL,
    model_type TEXT NOT NULL CHECK (model_type IN ('text', 'image')),
    notes TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS app_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    gemini_api_key_enc TEXT,
    gemini_api_key_hint TEXT,
    active_text_model_id TEXT NOT NULL REFERENCES ai_models(model_id) ON UPDATE CASCADE,
    active_image_model_id TEXT NOT NULL REFERENCES ai_models(model_id) ON UPDATE CASCADE,
    image_generation_mode TEXT NOT NULL DEFAULT 'auto' CHECK (image_generation_mode IN ('auto', 'off')),
    max_images_per_unit INTEGER NOT NULL DEFAULT 2 CHECK (max_images_per_unit >= 0 AND max_images_per_unit <= 5),
    image_storage_provider TEXT NOT NULL DEFAULT 'local' CHECK (image_storage_provider IN ('local', 'r2')),
    r2_account_id TEXT,
    r2_bucket_name TEXT,
    r2_access_key_id_enc TEXT,
    r2_access_key_id_hint TEXT,
    r2_secret_access_key_enc TEXT,
    r2_secret_access_key_hint TEXT,
    r2_public_base_url TEXT,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS topics (
    id UUID PRIMARY KEY,
    creator_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    prompt TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    difficulty TEXT NOT NULL DEFAULT 'beginner',
    icon_emoji TEXT NOT NULL DEFAULT '🌱',
    accent_color TEXT NOT NULL DEFAULT '#58CC02',
    learning_goal TEXT NOT NULL DEFAULT '',
    generation_status TEXT NOT NULL DEFAULT 'generating' CHECK (generation_status IN ('generating', 'ready', 'partial_failed')),
    share_code TEXT UNIQUE NOT NULL,
    share_link_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS units (
    id UUID PRIMARY KEY,
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    order_index INTEGER NOT NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    color_theme TEXT NOT NULL DEFAULT 'green',
    learning_objectives JSONB NOT NULL DEFAULT '[]'::jsonb,
    generation_status TEXT NOT NULL DEFAULT 'pending' CHECK (generation_status IN ('pending', 'generating', 'ready', 'failed')),
    generation_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(topic_id, order_index)
);

CREATE TABLE IF NOT EXISTS levels (
    id UUID PRIMARY KEY,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    order_index INTEGER NOT NULL,
    title TEXT NOT NULL,
    subtitle TEXT NOT NULL DEFAULT '',
    level_type TEXT NOT NULL DEFAULT 'lesson' CHECK (level_type IN ('lesson', 'practice', 'boss_review')),
    xp_reward INTEGER NOT NULL DEFAULT 20,
    needs_image BOOLEAN NOT NULL DEFAULT FALSE,
    image_prompt TEXT,
    image_url TEXT,
    image_status TEXT NOT NULL DEFAULT 'none' CHECK (image_status IN ('none', 'pending', 'ready', 'failed')),
    content_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(unit_id, order_index)
);

CREATE TABLE IF NOT EXISTS topic_enrollments (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    role TEXT NOT NULL DEFAULT 'owner' CHECK (role IN ('owner', 'shared')),
    total_xp INTEGER NOT NULL DEFAULT 0,
    total_score INTEGER NOT NULL DEFAULT 0,
    levels_completed INTEGER NOT NULL DEFAULT 0,
    last_played_at TIMESTAMPTZ,
    enrolled_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, topic_id)
);

CREATE TABLE IF NOT EXISTS topic_shares (
    id UUID PRIMARY KEY,
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    shared_by_user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    shared_with_user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'accepted')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(topic_id, shared_with_user_id)
);

CREATE TABLE IF NOT EXISTS user_level_progress (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    level_id UUID NOT NULL REFERENCES levels(id) ON DELETE CASCADE,
    completed BOOLEAN NOT NULL DEFAULT FALSE,
    best_score INTEGER NOT NULL DEFAULT 0,
    best_accuracy REAL NOT NULL DEFAULT 0,
    stars INTEGER NOT NULL DEFAULT 0,
    xp_earned INTEGER NOT NULL DEFAULT 0,
    attempts INTEGER NOT NULL DEFAULT 0,
    completed_at TIMESTAMPTZ,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, level_id)
);

CREATE TABLE IF NOT EXISTS user_mistake_reviews (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    level_id UUID NOT NULL REFERENCES levels(id) ON DELETE CASCADE,
    exercise_id TEXT NOT NULL,
    exercise_snapshot JSONB NOT NULL,
    times_missed INTEGER NOT NULL DEFAULT 1,
    times_reviewed INTEGER NOT NULL DEFAULT 0,
    interval_days INTEGER NOT NULL DEFAULT 1,
    ease_factor REAL NOT NULL DEFAULT 2.5,
    next_review_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_missed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, level_id, exercise_id)
);

CREATE INDEX IF NOT EXISTS idx_units_topic ON units(topic_id, order_index);
CREATE INDEX IF NOT EXISTS idx_levels_unit ON levels(unit_id, order_index);
CREATE INDEX IF NOT EXISTS idx_levels_topic ON levels(topic_id);
CREATE INDEX IF NOT EXISTS idx_enrollments_user ON topic_enrollments(user_id);
CREATE INDEX IF NOT EXISTS idx_shares_recipient ON topic_shares(shared_with_user_id, status);
CREATE INDEX IF NOT EXISTS idx_progress_user_topic ON user_level_progress(user_id, topic_id);
CREATE INDEX IF NOT EXISTS idx_mistakes_due ON user_mistake_reviews(user_id, next_review_at);

-- Seed default Gemini models (manageable at runtime via Settings -> Model Manager)
INSERT INTO ai_models (id, model_id, display_name, model_type, notes)
VALUES
    ('11111111-1111-1111-1111-111111111101', 'gemini-2.5-flash', 'Gemini 2.5 Flash', 'text', 'Fast, cost-effective structured lesson & exercise generation'),
    ('11111111-1111-1111-1111-111111111102', 'gemini-2.5-pro', 'Gemini 2.5 Pro', 'text', 'Deep reasoning for complex technical or academic subjects'),
    ('11111111-1111-1111-1111-111111111103', 'gemini-nano-banana-2.1', 'Gemini Nano Banana 2.1', 'image', 'Default fast illustration & diagram generator'),
    ('11111111-1111-1111-1111-111111111104', 'gemini-2.5-flash-image', 'Gemini 2.5 Flash Image', 'image', 'Native Gemini multimodal image generation')
ON CONFLICT (model_id) DO NOTHING;

INSERT INTO app_settings (
    id,
    active_text_model_id,
    active_image_model_id,
    image_generation_mode,
    max_images_per_unit,
    image_storage_provider
)
VALUES (
    1,
    'gemini-2.5-flash',
    'gemini-nano-banana-2.1',
    'auto',
    2,
    'local'
)
ON CONFLICT (id) DO NOTHING;
