-- Cycle 41: offline practice (additive only).
-- Sessions credited from an offline pack: never a best time (device clock).
ALTER TABLE practice_sessions ADD COLUMN IF NOT EXISTS offline BOOLEAN NOT NULL DEFAULT FALSE;

-- A pack issued to a user: valid until expires_at; results accepted until expires_at + 7 days.
CREATE TABLE IF NOT EXISTS offline_packs (
    id          UUID        PRIMARY KEY,
    user_id     BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at  TIMESTAMPTZ NOT NULL
);
CREATE INDEX IF NOT EXISTS offline_packs_user_idx ON offline_packs (user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS offline_packs_expires_idx ON offline_packs (expires_at);

-- One server-issued session of a pack. synced_at / practice_session_id are set exactly once, in
-- the transaction that credits it.
CREATE TABLE IF NOT EXISTS offline_sessions (
    id                  UUID        PRIMARY KEY,
    pack_id             UUID        NOT NULL REFERENCES offline_packs(id) ON DELETE CASCADE,
    user_id             BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    skill_id            INTEGER     NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    idx                 INTEGER     NOT NULL,
    total               INTEGER     NOT NULL,
    synced_at           TIMESTAMPTZ,
    practice_session_id UUID        UNIQUE REFERENCES practice_sessions(id) ON DELETE SET NULL,
    UNIQUE (pack_id, idx)
);
CREATE INDEX IF NOT EXISTS offline_sessions_user_idx ON offline_sessions (user_id);

-- The issued questions with their answers (never sent to the client before sync).
CREATE TABLE IF NOT EXISTS offline_questions (
    id                  UUID        PRIMARY KEY,
    offline_session_id  UUID        NOT NULL REFERENCES offline_sessions(id) ON DELETE CASCADE,
    idx                 INTEGER     NOT NULL,
    kind                TEXT        NOT NULL,
    prompt              JSONB       NOT NULL,
    expression          TEXT        NOT NULL,
    choices             JSONB,
    answer              TEXT        NOT NULL,
    explanation         JSONB,
    input               TEXT,
    lowest_terms        BOOLEAN     NOT NULL DEFAULT FALSE,
    figure              JSONB,
    tolerance           TEXT,
    UNIQUE (offline_session_id, idx)
);
