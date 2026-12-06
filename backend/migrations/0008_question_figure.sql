-- Cycle 10: figures and numeric tolerance per question (additive; old rows keep NULL).
ALTER TABLE session_questions ADD COLUMN IF NOT EXISTS figure JSONB;
ALTER TABLE session_questions ADD COLUMN IF NOT EXISTS tolerance TEXT;
