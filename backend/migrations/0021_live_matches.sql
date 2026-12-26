-- Cycle 51: Live Match (additive only). Rooms live in the API's memory; only finished matches are
-- stored, and nothing here changes XP, stars, streaks, badges or leaderboards.

-- Nothing personal: who played is in live_match_players.
CREATE TABLE IF NOT EXISTS live_matches (
    id             UUID        PRIMARY KEY,
    skill_ids      INTEGER[]   NOT NULL,
    questions      INTEGER     NOT NULL,
    -- Rounds played to the end (sudden death included); fewer than `questions` if the host ended it.
    rounds_played  INTEGER     NOT NULL,
    pace           TEXT        NOT NULL CHECK (pace IN ('quick', 'normal', 'notebook')),
    sudden_death   BOOLEAN     NOT NULL DEFAULT FALSE,
    started_at     TIMESTAMPTZ NOT NULL,
    finished_at    TIMESTAMPTZ NOT NULL
);

-- `position`: NULL when nobody scored. Shared places have the same position.
CREATE TABLE IF NOT EXISTS live_match_players (
    match_id  UUID     NOT NULL REFERENCES live_matches(id) ON DELETE CASCADE,
    user_id   BIGINT   NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    score     INTEGER  NOT NULL,
    position  INTEGER,
    winner    BOOLEAN  NOT NULL DEFAULT FALSE,
    PRIMARY KEY (match_id, user_id)
);
CREATE INDEX IF NOT EXISTS live_match_players_user_idx ON live_match_players (user_id);
