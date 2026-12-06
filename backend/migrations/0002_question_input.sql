-- Cycle 4: answer format per question (additive; old rows keep NULL / false).
ALTER TABLE session_questions ADD COLUMN IF NOT EXISTS input TEXT;
ALTER TABLE session_questions ADD COLUMN IF NOT EXISTS lowest_terms BOOLEAN NOT NULL DEFAULT FALSE;
