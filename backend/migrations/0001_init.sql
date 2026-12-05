-- Cycle 1: users, auth sessions, curriculum, progress, practice sessions.

CREATE TABLE users (
    id                    BIGSERIAL PRIMARY KEY,
    email                 TEXT        NOT NULL,
    username              TEXT        NOT NULL,
    password_hash         TEXT        NOT NULL,
    is_admin              BOOLEAN     NOT NULL DEFAULT FALSE,
    must_change_password  BOOLEAN     NOT NULL DEFAULT FALSE,
    locale                TEXT        NOT NULL DEFAULT 'en',
    xp                    BIGINT      NOT NULL DEFAULT 0,
    streak_days           INTEGER     NOT NULL DEFAULT 0,
    last_active_date      DATE,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX users_email_key ON users (lower(email));
CREATE UNIQUE INDEX users_username_key ON users (lower(username));

CREATE TABLE auth_sessions (
    token_hash  TEXT        PRIMARY KEY,
    user_id     BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at  TIMESTAMPTZ NOT NULL
);
CREATE INDEX auth_sessions_user_idx ON auth_sessions (user_id);
CREATE INDEX auth_sessions_expires_idx ON auth_sessions (expires_at);

CREATE TABLE worlds (
    id          SERIAL PRIMARY KEY,
    key         TEXT    NOT NULL UNIQUE,
    ord         INTEGER NOT NULL,
    title       JSONB   NOT NULL,
    description JSONB   NOT NULL
);

CREATE TABLE skills (
    id          SERIAL PRIMARY KEY,
    key         TEXT    NOT NULL UNIQUE,
    world_id    INTEGER NOT NULL REFERENCES worlds(id),
    ord         INTEGER NOT NULL,
    title       JSONB   NOT NULL,
    description JSONB   NOT NULL
);
CREATE INDEX skills_world_idx ON skills (world_id);

CREATE TABLE skill_progress (
    user_id     BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    skill_id    INTEGER     NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    stars       SMALLINT    NOT NULL DEFAULT 0,
    best_score  INTEGER     NOT NULL DEFAULT 0,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, skill_id)
);

CREATE TABLE practice_sessions (
    id             UUID        PRIMARY KEY,
    user_id        BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    skill_id       INTEGER     NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    total          INTEGER     NOT NULL,
    correct_count  INTEGER,
    stars          SMALLINT,
    xp_gained      INTEGER,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at    TIMESTAMPTZ
);
CREATE INDEX practice_sessions_user_idx ON practice_sessions (user_id);

CREATE TABLE session_questions (
    id           UUID        PRIMARY KEY,
    session_id   UUID        NOT NULL REFERENCES practice_sessions(id) ON DELETE CASCADE,
    idx          INTEGER     NOT NULL,
    kind         TEXT        NOT NULL,
    prompt       JSONB       NOT NULL,
    expression   TEXT        NOT NULL,
    choices      JSONB,
    answer       TEXT        NOT NULL,
    explanation  JSONB,
    user_answer  TEXT,
    correct      BOOLEAN,
    answered_at  TIMESTAMPTZ,
    UNIQUE (session_id, idx)
);
