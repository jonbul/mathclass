-- Cycle 11: world skip exams (additive only; existing progress is untouched).

-- One row per exam attempt. `finished_at` is NULL while running; an expired attempt is closed
-- with finished_at = expires_at, expired = TRUE.
CREATE TABLE IF NOT EXISTS world_exams (
    id             UUID        PRIMARY KEY,
    user_id        BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    world_id       INTEGER     NOT NULL REFERENCES worlds(id) ON DELETE CASCADE,
    total          INTEGER     NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at     TIMESTAMPTZ NOT NULL,
    finished_at    TIMESTAMPTZ,
    correct_count  INTEGER,
    passed         BOOLEAN,
    expired        BOOLEAN     NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS world_exams_user_world_idx ON world_exams (user_id, world_id);
-- At most one running exam per user.
CREATE UNIQUE INDEX IF NOT EXISTS world_exams_one_active_idx
    ON world_exams (user_id) WHERE finished_at IS NULL;

-- Exam questions: like session_questions plus the skill each question tests.
CREATE TABLE IF NOT EXISTS exam_questions (
    id           UUID        PRIMARY KEY,
    exam_id      UUID        NOT NULL REFERENCES world_exams(id) ON DELETE CASCADE,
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
    UNIQUE (exam_id, idx)
);

-- Worlds unlocked by a passed exam (permanent).
CREATE TABLE IF NOT EXISTS world_unlocks (
    user_id      BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    world_id     INTEGER     NOT NULL REFERENCES worlds(id) ON DELETE CASCADE,
    exam_id      UUID        REFERENCES world_exams(id) ON DELETE SET NULL,
    unlocked_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, world_id)
);
