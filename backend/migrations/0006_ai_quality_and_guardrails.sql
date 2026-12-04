ALTER TABLE topics
    ADD COLUMN IF NOT EXISTS quality_score INTEGER,
    ADD COLUMN IF NOT EXISTS quality_report JSONB;

ALTER TABLE units
    ADD COLUMN IF NOT EXISTS quality_score INTEGER,
    ADD COLUMN IF NOT EXISTS quality_report JSONB,
    ADD COLUMN IF NOT EXISTS generation_stage TEXT NOT NULL DEFAULT 'ready';

UPDATE units
SET generation_stage = generation_status
WHERE generation_stage = 'ready' AND generation_status <> 'ready';
