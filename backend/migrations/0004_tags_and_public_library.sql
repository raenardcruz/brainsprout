ALTER TABLE topics
    ADD COLUMN IF NOT EXISTS is_public BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS published_at TIMESTAMPTZ;

CREATE TABLE IF NOT EXISTS tags (
    id UUID PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS topic_tags (
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    tag_id UUID NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (topic_id, tag_id)
);

CREATE INDEX IF NOT EXISTS idx_topics_public ON topics(is_public, published_at DESC) WHERE is_public = TRUE;
CREATE INDEX IF NOT EXISTS idx_topic_tags_tag ON topic_tags(tag_id);
CREATE INDEX IF NOT EXISTS idx_topic_tags_topic ON topic_tags(topic_id);
CREATE INDEX IF NOT EXISTS idx_tags_name ON tags(name);
