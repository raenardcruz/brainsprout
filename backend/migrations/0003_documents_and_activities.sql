ALTER TABLE topics
    ADD COLUMN IF NOT EXISTS activity_mode TEXT NOT NULL DEFAULT 'auto'
    CHECK (activity_mode IN ('auto', 'hands_on', 'quiz_only'));

CREATE TABLE IF NOT EXISTS topic_documents (
    id UUID PRIMARY KEY,
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    filename TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    text_content TEXT,
    binary_base64 TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_topic_documents_topic ON topic_documents(topic_id, created_at);
