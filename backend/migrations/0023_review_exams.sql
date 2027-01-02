-- Cycle 58: exams of finished worlds, repeated to review: no unlock, no cooldown, no badge.
ALTER TABLE world_exams ADD COLUMN IF NOT EXISTS review BOOLEAN NOT NULL DEFAULT FALSE;
