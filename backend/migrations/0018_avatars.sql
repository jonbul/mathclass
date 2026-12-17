-- Cycle 40: avatars & unlockable cosmetics (additive only).
-- The chosen avatar: {face, hair, hair_color, eyes, mouth, accessory, background, frame} part
-- ids, validated by the server. NULL = the deterministic default derived from the user id.
ALTER TABLE users ADD COLUMN IF NOT EXISTS avatar JSONB;
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'users_avatar_object_check') THEN
        ALTER TABLE users ADD CONSTRAINT users_avatar_object_check
            CHECK (avatar IS NULL OR jsonb_typeof(avatar) = 'object');
    END IF;
END $$;

-- Lockable parts already announced to the player ("New look unlocked!"): one row per user and
-- part, so each unlock is announced exactly once even with concurrent finishes.
CREATE TABLE IF NOT EXISTS user_cosmetics (
    user_id     BIGINT      NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    part_id     TEXT        NOT NULL,
    unlocked_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, part_id)
);

-- Silent backfill: parts existing players already deserve (from their earned badges, the same
-- rules as src/avatar.rs) are recorded without a toast. Idempotent.
INSERT INTO user_cosmetics (user_id, part_id)
SELECT user_id, 'crown' FROM user_badges
 WHERE badge_key LIKE 'world\_complete\_%'
 GROUP BY user_id HAVING COUNT(*) >= 3
UNION
SELECT user_id, 'star_clip' FROM user_badges WHERE badge_key = 'streak_7'
UNION
SELECT user_id, 'headphones' FROM user_badges GROUP BY user_id HAVING COUNT(*) >= 10
UNION
SELECT user_id, 'gold' FROM user_badges WHERE badge_key = 'level_10'
UNION
SELECT b.user_id, 'planet_' || w.world_key
  FROM user_badges b
  JOIN (VALUES
            (1, 'numbers'),
            (2, 'addition_subtraction'),
            (3, 'multiplication_division'),
            (4, 'fractions_decimals'),
            (5, 'percent_ratio'),
            (6, 'integers_powers'),
            (7, 'algebra_1'),
            (8, 'geometry'),
            (9, 'algebra_2'),
            (10, 'trigonometry'),
            (11, 'calculus'),
            (12, 'statistics'),
            (13, 'coordinates'),
            (14, 'exp_log'),
            (15, 'adv_calculus'),
            (16, 'logic_matrices')) AS w(n, world_key)
    ON b.badge_key = 'world_complete_' || w.n
ON CONFLICT (user_id, part_id) DO NOTHING;
