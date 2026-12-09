-- Cycle 24: content updates ("New in MathClass" notices and `is_new`). Additive only.

-- Release time of each notice of the server's fixed list: the first server run with the entry.
CREATE TABLE IF NOT EXISTS content_update_releases (
    id          TEXT        PRIMARY KEY,
    released_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Notices a player has marked seen.
CREATE TABLE IF NOT EXISTS content_update_seen (
    user_id    BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    update_id  TEXT        NOT NULL,
    seen_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, update_id)
);

-- New worlds/skills a player has opened (clears their `is_new`).
CREATE TABLE IF NOT EXISTS content_opened (
    user_id    BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind       TEXT        NOT NULL CHECK (kind IN ('world', 'skill')),
    key        TEXT        NOT NULL,
    opened_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, kind, key)
);
