-- Cycle 6: best time per skill, user suggestions (additive only).

-- Fastest finished session with >= 1 star (ms). NULL = none yet. Backfilled at startup
-- (idempotent, see progress::BEST_TIME_BACKFILL_SQL).
ALTER TABLE skill_progress ADD COLUMN IF NOT EXISTS best_time_ms BIGINT;

CREATE TABLE IF NOT EXISTS suggestions (
    id           BIGSERIAL   PRIMARY KEY,
    user_id      BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    text         TEXT        NOT NULL,
    locale       TEXT        NOT NULL,
    status       TEXT        NOT NULL DEFAULT 'pending'
                             CHECK (status IN ('pending', 'accepted', 'rejected')),
    reason       TEXT,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    reviewed_at  TIMESTAMPTZ,
    reviewed_by  BIGINT      REFERENCES users(id) ON DELETE SET NULL
);
CREATE INDEX IF NOT EXISTS suggestions_user_idx ON suggestions (user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS suggestions_status_idx ON suggestions (status, created_at DESC);
