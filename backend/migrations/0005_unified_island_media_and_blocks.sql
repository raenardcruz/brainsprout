-- Unified IsleMind + BrainSprout Schema, Media Assets, Custom 3D Models, and Content Blocks

ALTER TABLE users
    ADD COLUMN IF NOT EXISTS review_streak INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS bgm_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS bgm_volume REAL NOT NULL DEFAULT 0.35,
    ADD COLUMN IF NOT EXISTS preferred_game_mode TEXT NOT NULL DEFAULT 'quest'
        CHECK (preferred_game_mode IN ('quest', 'island'));

ALTER TABLE topics
    ADD COLUMN IF NOT EXISTS biome TEXT NOT NULL DEFAULT 'meadow'
        CHECK (biome IN ('meadow', 'autumn', 'tropical', 'alpine')),
    ADD COLUMN IF NOT EXISTS source_type TEXT NOT NULL DEFAULT 'ai'
        CHECK (source_type IN ('ai', 'manual', 'imported'));

ALTER TABLE units
    ADD COLUMN IF NOT EXISTS building_type TEXT NOT NULL DEFAULT 'hut';

ALTER TABLE levels
    ADD COLUMN IF NOT EXISTS difficulty TEXT NOT NULL DEFAULT 'easy'
        CHECK (difficulty IN ('easy', 'medium', 'hard'));

ALTER TABLE topic_enrollments
    ADD COLUMN IF NOT EXISTS island_wood INTEGER NOT NULL DEFAULT 0 CHECK (island_wood >= 0),
    ADD COLUMN IF NOT EXISTS island_stone INTEGER NOT NULL DEFAULT 0 CHECK (island_stone >= 0),
    ADD COLUMN IF NOT EXISTS island_shields INTEGER NOT NULL DEFAULT 0 CHECK (island_shields >= 0),
    ADD COLUMN IF NOT EXISTS island_pos_x REAL,
    ADD COLUMN IF NOT EXISTS island_pos_z REAL,
    ADD COLUMN IF NOT EXISTS island_sort_order INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS decor_initialized BOOLEAN NOT NULL DEFAULT FALSE;

ALTER TABLE user_level_progress
    ADD COLUMN IF NOT EXISTS island_reward_claimed BOOLEAN NOT NULL DEFAULT FALSE;

CREATE TABLE IF NOT EXISTS user_unit_island_state (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,
    position_x REAL NOT NULL DEFAULT 0.0,
    position_y REAL NOT NULL DEFAULT 0.31,
    position_z REAL NOT NULL DEFAULT 0.0,
    upgrade_level INTEGER NOT NULL DEFAULT 0 CHECK (upgrade_level BETWEEN 0 AND 3),
    mastery_level INTEGER NOT NULL DEFAULT 0,
    last_reviewed_at TIMESTAMPTZ,
    next_review_at TIMESTAMPTZ,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, unit_id)
);

CREATE TABLE IF NOT EXISTS unit_review_questions (
    id UUID PRIMARY KEY,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,
    prompt TEXT NOT NULL,
    options JSONB NOT NULL,
    correct_option INTEGER NOT NULL,
    explanation TEXT NOT NULL DEFAULT '',
    is_ai_generated BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS custom_3d_models (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    file_name TEXT NOT NULL UNIQUE,
    storage_ref TEXT NOT NULL,
    original_file_name TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    file_size_bytes BIGINT NOT NULL,
    wood_cost INTEGER NOT NULL DEFAULT 25 CHECK (wood_cost >= 0),
    stone_cost INTEGER NOT NULL DEFAULT 15 CHECK (stone_cost >= 0),
    scale REAL NOT NULL DEFAULT 1.0,
    y_offset REAL NOT NULL DEFAULT 0.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS user_island_structures (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    summary_content TEXT NOT NULL DEFAULT '',
    building_type TEXT NOT NULL DEFAULT 'gazebo',
    custom_model_id UUID REFERENCES custom_3d_models(id) ON DELETE SET NULL,
    position_x REAL NOT NULL DEFAULT 0.0,
    position_y REAL NOT NULL DEFAULT 0.31,
    position_z REAL NOT NULL DEFAULT 0.0,
    wood_cost INTEGER NOT NULL DEFAULT 0 CHECK (wood_cost >= 0),
    stone_cost INTEGER NOT NULL DEFAULT 0 CHECK (stone_cost >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS user_island_decor (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    asset_type TEXT NOT NULL,
    position_x REAL NOT NULL,
    position_y REAL NOT NULL,
    position_z REAL NOT NULL,
    rotation_y REAL NOT NULL DEFAULT 0.0,
    scale REAL NOT NULL DEFAULT 1.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS media_assets (
    id UUID PRIMARY KEY,
    uploader_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    media_type TEXT NOT NULL CHECK (media_type IN ('image', 'audio', 'video')),
    original_filename TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    size_bytes BIGINT NOT NULL,
    storage_ref TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_unit_island_user_topic ON user_unit_island_state(user_id, topic_id);
CREATE INDEX IF NOT EXISTS idx_unit_island_due ON user_unit_island_state(user_id, next_review_at);
CREATE INDEX IF NOT EXISTS idx_unit_review_questions_unit ON unit_review_questions(unit_id, is_ai_generated, created_at);
CREATE INDEX IF NOT EXISTS idx_user_island_structures_user_topic ON user_island_structures(user_id, topic_id);
CREATE INDEX IF NOT EXISTS idx_user_island_decor_user_topic ON user_island_decor(user_id, topic_id);
CREATE INDEX IF NOT EXISTS idx_media_assets_uploader ON media_assets(uploader_id, created_at DESC);
