-- Cycle 16: "Fix my mistakes" (additive only; existing rows keep their meaning).

-- Session kind: every existing session is a normal practice session.
ALTER TABLE practice_sessions ADD COLUMN IF NOT EXISTS kind TEXT NOT NULL DEFAULT 'practice'
    CHECK (kind IN ('practice', 'mistakes'));

-- Mistakes-session questions: the question's own skill (a mistakes session mixes skills; NULL =
-- the session's skill, as before), the targeted topic's diagnosis code (NULL = the skill's
-- "other mistakes" topic) and the generator position used (difficulty 0..9).
ALTER TABLE session_questions ADD COLUMN IF NOT EXISTS skill_id INTEGER
    REFERENCES skills(id) ON DELETE CASCADE;
ALTER TABLE session_questions ADD COLUMN IF NOT EXISTS topic_code TEXT;
ALTER TABLE session_questions ADD COLUMN IF NOT EXISTS difficulty SMALLINT;

-- One row per topic fix. `code` '' = no diagnosis code. `last_seen` = the topic's last
-- occurrence when it was fixed: unique, so a fix is recorded once per occurrence even when
-- answers race.
CREATE TABLE IF NOT EXISTS mistake_fixes (
    id          BIGSERIAL   PRIMARY KEY,
    user_id     BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    skill_id    INTEGER     NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    code        TEXT        NOT NULL DEFAULT '',
    last_seen   TIMESTAMPTZ NOT NULL,
    fixed_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    session_id  UUID        REFERENCES practice_sessions(id) ON DELETE SET NULL,
    UNIQUE (user_id, skill_id, code, last_seen)
);
CREATE INDEX IF NOT EXISTS mistake_fixes_session_idx ON mistake_fixes (session_id);
