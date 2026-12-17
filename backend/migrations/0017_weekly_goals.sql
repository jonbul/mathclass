-- Cycle 36: weekly goals & streak shields (additive only).
-- Goal: both columns NULL (no goal, the default) or an allowed (kind, target) pair.
ALTER TABLE users ADD COLUMN IF NOT EXISTS weekly_goal_kind TEXT;
ALTER TABLE users ADD COLUMN IF NOT EXISTS weekly_goal_target INTEGER;
-- Streak shields held (0..2) and the pending "your shield saved your N-day streak" notice.
ALTER TABLE users ADD COLUMN IF NOT EXISTS streak_shields INTEGER NOT NULL DEFAULT 0;
ALTER TABLE users ADD COLUMN IF NOT EXISTS shield_used_notice INTEGER;
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'users_weekly_goal_check') THEN
        ALTER TABLE users ADD CONSTRAINT users_weekly_goal_check CHECK (
            (weekly_goal_kind IS NULL AND weekly_goal_target IS NULL)
            OR (weekly_goal_kind = 'sessions' AND weekly_goal_target IN (3, 5, 7))
            OR (weekly_goal_kind = 'stars' AND weekly_goal_target IN (5, 10, 20)));
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'users_streak_shields_check') THEN
        ALTER TABLE users ADD CONSTRAINT users_streak_shields_check
            CHECK (streak_shields BETWEEN 0 AND 2);
    END IF;
END $$;

-- One row per user and UTC week (Monday): progress counters, the goal in force and the reach.
CREATE TABLE IF NOT EXISTS weekly_goals (
    user_id        BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    week_start     DATE        NOT NULL CHECK (EXTRACT(ISODOW FROM week_start) = 1),
    sessions       INTEGER     NOT NULL DEFAULT 0 CHECK (sessions >= 0),
    stars          INTEGER     NOT NULL DEFAULT 0 CHECK (stars >= 0),
    goal_kind      TEXT,
    goal_target    INTEGER,
    reached_at     TIMESTAMPTZ,
    reached_kind   TEXT,
    reached_target INTEGER,
    bonus_xp       INTEGER     NOT NULL DEFAULT 0,
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, week_start)
);

-- The weekly bonus XP event: at most one per user and week (NULL for every other event).
ALTER TABLE xp_events ADD COLUMN IF NOT EXISTS weekly_goal_week DATE;
CREATE UNIQUE INDEX IF NOT EXISTS xp_events_weekly_goal_uniq
    ON xp_events (user_id, weekly_goal_week);
