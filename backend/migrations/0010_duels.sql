-- Cycle 12: friend duels (additive only). No free text between users is ever stored here:
-- reactions are a closed enum.

-- One row per duel. `status`: pending | active | finished | declined | cancelled | expired.
-- `result` (finished only): challenger | challenged | draw.
CREATE TABLE IF NOT EXISTS duels (
    id             UUID        PRIMARY KEY,
    challenger_id  BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    challenged_id  BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    skill_id       INTEGER     NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    total          INTEGER     NOT NULL,
    status         TEXT        NOT NULL DEFAULT 'pending'
                   CHECK (status IN ('pending', 'active', 'finished', 'declined', 'cancelled', 'expired')),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    accepted_at    TIMESTAMPTZ,
    expires_at     TIMESTAMPTZ NOT NULL,
    ended_at       TIMESTAMPTZ,
    result         TEXT        CHECK (result IN ('challenger', 'challenged', 'draw')),
    forfeit        BOOLEAN     NOT NULL DEFAULT FALSE,
    end_reason     TEXT        CHECK (end_reason IN ('played', 'forfeit', 'declined', 'cancelled', 'unfriended', 'expired')),
    rematch_of     UUID        REFERENCES duels(id) ON DELETE SET NULL,
    CHECK (challenger_id <> challenged_id)
);
CREATE INDEX IF NOT EXISTS duels_challenger_idx ON duels (challenger_id, created_at DESC);
CREATE INDEX IF NOT EXISTS duels_challenged_idx ON duels (challenged_id, created_at DESC);
-- At most one open duel per pair of users, whoever challenged.
CREATE UNIQUE INDEX IF NOT EXISTS duels_one_open_per_pair_idx
    ON duels (LEAST(challenger_id, challenged_id), GREATEST(challenger_id, challenged_id))
    WHERE status IN ('pending', 'active');

-- The duel's questions, generated once and shared by both players.
CREATE TABLE IF NOT EXISTS duel_questions (
    id           UUID        PRIMARY KEY,
    duel_id      UUID        NOT NULL REFERENCES duels(id) ON DELETE CASCADE,
    idx          INTEGER     NOT NULL,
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
    UNIQUE (duel_id, idx)
);

-- One play per player and duel. `finished_at` is NULL while running; a play past its deadline
-- is closed with finished_at = deadline.
CREATE TABLE IF NOT EXISTS duel_plays (
    duel_id        UUID        NOT NULL REFERENCES duels(id) ON DELETE CASCADE,
    user_id        BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    started_at     TIMESTAMPTZ NOT NULL,
    deadline       TIMESTAMPTZ NOT NULL,
    finished_at    TIMESTAMPTZ,
    correct_count  INTEGER,
    duration_ms    BIGINT,
    PRIMARY KEY (duel_id, user_id)
);

-- Each player's answers (one per question and player).
CREATE TABLE IF NOT EXISTS duel_answers (
    question_id  UUID        NOT NULL REFERENCES duel_questions(id) ON DELETE CASCADE,
    user_id      BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    duel_id      UUID        NOT NULL REFERENCES duels(id) ON DELETE CASCADE,
    user_answer  TEXT        NOT NULL,
    correct      BOOLEAN     NOT NULL,
    answered_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (question_id, user_id)
);
CREATE INDEX IF NOT EXISTS duel_answers_duel_user_idx ON duel_answers (duel_id, user_id);

-- One predefined reaction per player and finished duel (closed enum, never text).
CREATE TABLE IF NOT EXISTS duel_reactions (
    duel_id     UUID        NOT NULL REFERENCES duels(id) ON DELETE CASCADE,
    user_id     BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    reaction    TEXT        NOT NULL CHECK (reaction IN ('well_played', 'rematch', 'good_game')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (duel_id, user_id)
);
