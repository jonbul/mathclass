-- Cycle 7: per-user "lesson seen" flag (additive only).
CREATE TABLE IF NOT EXISTS lesson_views (
    user_id   BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    skill_id  INTEGER     NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    seen_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, skill_id)
);
