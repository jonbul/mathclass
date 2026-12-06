-- Cycle 5: badges, XP history for leaderboards, leaderboard privacy (additive only).

ALTER TABLE users ADD COLUMN IF NOT EXISTS show_on_leaderboard BOOLEAN NOT NULL DEFAULT TRUE;

CREATE TABLE IF NOT EXISTS user_badges (
    user_id    BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    badge_key  TEXT        NOT NULL,
    earned_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, badge_key)
);

-- One row per finished practice session (amount = xp_gained). `session_id` is unique so the
-- backfill (run at every startup) and the finish handler can never double count.
CREATE TABLE IF NOT EXISTS xp_events (
    id          BIGSERIAL   PRIMARY KEY,
    user_id     BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    amount      BIGINT      NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    session_id  UUID        UNIQUE REFERENCES practice_sessions(id) ON DELETE SET NULL
);
CREATE INDEX IF NOT EXISTS xp_events_created_idx ON xp_events (created_at, user_id);
CREATE INDEX IF NOT EXISTS xp_events_user_idx ON xp_events (user_id);
