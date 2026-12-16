-- Cycle 33: classroom mode (additive only; existing rows keep their meaning).

-- Teachers are granted by the admin.
ALTER TABLE users ADD COLUMN IF NOT EXISTS is_teacher BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE users ADD COLUMN IF NOT EXISTS teacher_since TIMESTAMPTZ;

-- A teacher's class. `archived_at` set = read-only, no members, purged 30 days later.
CREATE TABLE IF NOT EXISTS classes (
    id          BIGSERIAL   PRIMARY KEY,
    teacher_id  BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name        TEXT        NOT NULL,
    join_code   TEXT        NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    archived_at TIMESTAMPTZ
);
CREATE UNIQUE INDEX IF NOT EXISTS classes_join_code_key ON classes (join_code);
CREATE INDEX IF NOT EXISTS classes_teacher_idx ON classes (teacher_id);

-- Pupils of a class (a row exists only while the pupil is in the class).
CREATE TABLE IF NOT EXISTS class_members (
    class_id   BIGINT      NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    user_id    BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    joined_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (class_id, user_id)
);
CREATE INDEX IF NOT EXISTS class_members_user_idx ON class_members (user_id);

-- Assignments: a skill to practise or a world's skip exam (exactly one of the two).
CREATE TABLE IF NOT EXISTS class_assignments (
    id          BIGSERIAL   PRIMARY KEY,
    class_id    BIGINT      NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    skill_id    INTEGER     REFERENCES skills(id) ON DELETE CASCADE,
    world_id    INTEGER     REFERENCES worlds(id) ON DELETE CASCADE,
    due_date    DATE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    closed_at   TIMESTAMPTZ,
    CHECK ((skill_id IS NULL) <> (world_id IS NULL))
);
CREATE INDEX IF NOT EXISTS class_assignments_class_idx ON class_assignments (class_id);
