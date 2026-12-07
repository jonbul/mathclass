-- Cycle 14: daily challenge (additive only; existing data is untouched).

-- One challenge per user and Europe/Madrid day (`day`). `finished_at` is NULL while running; an
-- expired challenge is closed with finished_at = expires_at, expired = TRUE. `completed` = finished
-- with at least one answer (gives XP and a daily-streak day).
CREATE TABLE IF NOT EXISTS daily_challenges (
    id             UUID        PRIMARY KEY,
    user_id        BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    day            DATE        NOT NULL,
    total          INTEGER     NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at     TIMESTAMPTZ NOT NULL,
    finished_at    TIMESTAMPTZ,
    correct_count  INTEGER,
    completed      BOOLEAN     NOT NULL DEFAULT FALSE,
    expired        BOOLEAN     NOT NULL DEFAULT FALSE,
    xp_gained      INTEGER,
    UNIQUE (user_id, day)
);
CREATE INDEX IF NOT EXISTS daily_challenges_completed_idx
    ON daily_challenges (user_id, day) WHERE completed;

-- The challenge's questions (stored once: resuming gives the same set), with the tested skill.
CREATE TABLE IF NOT EXISTS daily_questions (
    id           UUID        PRIMARY KEY,
    challenge_id UUID        NOT NULL REFERENCES daily_challenges(id) ON DELETE CASCADE,
    idx          INTEGER     NOT NULL,
    skill_id     INTEGER     NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    kind         TEXT        NOT NULL,
    input        TEXT        NOT NULL,
    lowest_terms BOOLEAN     NOT NULL DEFAULT FALSE,
    prompt       JSONB       NOT NULL,
    expression   TEXT        NOT NULL,
    choices      JSONB,
    answer       TEXT        NOT NULL,
    explanation  JSONB,
    figure       JSONB,
    tolerance    TEXT,
    user_answer  TEXT,
    correct      BOOLEAN,
    answered_at  TIMESTAMPTZ,
    UNIQUE (challenge_id, idx)
);

-- XP history: one event per completed challenge (unique, so it can never be counted twice).
ALTER TABLE xp_events ADD COLUMN IF NOT EXISTS daily_challenge_id UUID
    UNIQUE REFERENCES daily_challenges(id) ON DELETE SET NULL;
