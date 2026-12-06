-- Cycle 8: friends (additive only). No free text between users is ever stored here.

-- Pending requests only: accepting, declining or cancelling deletes the row.
CREATE TABLE IF NOT EXISTS friend_requests (
    id            BIGSERIAL   PRIMARY KEY,
    from_user_id  BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    to_user_id    BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (from_user_id <> to_user_id)
);
-- At most one pending request per pair of users, whatever the direction.
CREATE UNIQUE INDEX IF NOT EXISTS friend_requests_pair_uidx
    ON friend_requests (LEAST(from_user_id, to_user_id), GREATEST(from_user_id, to_user_id));
CREATE INDEX IF NOT EXISTS friend_requests_from_idx ON friend_requests (from_user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS friend_requests_to_idx ON friend_requests (to_user_id, created_at DESC);

-- One row per friendship, stored once with user_a < user_b.
CREATE TABLE IF NOT EXISTS friendships (
    user_a      BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    user_b      BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_a, user_b),
    CHECK (user_a < user_b)
);
CREATE INDEX IF NOT EXISTS friendships_b_idx ON friendships (user_b);
