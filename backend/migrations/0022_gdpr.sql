-- Cycle 57 (GDPR; additive). Whether the player said they are 14 or older (Spain's age of digital
-- consent) and, if not, when a parent or guardian gave permission. NULL = not asked yet: the app asks.
-- No birth date is kept.
ALTER TABLE users ADD COLUMN IF NOT EXISTS age_group TEXT;
ALTER TABLE users ADD COLUMN IF NOT EXISTS age_confirmed_at TIMESTAMPTZ;
ALTER TABLE users ADD COLUMN IF NOT EXISTS parent_consent_at TIMESTAMPTZ;
ALTER TABLE users ADD CONSTRAINT users_age_check CHECK (
    age_group IS NULL
    OR (age_group = '14plus' AND age_confirmed_at IS NOT NULL AND parent_consent_at IS NULL)
    OR (age_group = 'under14' AND age_confirmed_at IS NOT NULL AND parent_consent_at IS NOT NULL)
);
-- New accounts are hidden from other players' leaderboards until they choose to appear.
ALTER TABLE users ALTER COLUMN show_on_leaderboard SET DEFAULT FALSE;
-- The last login, to delete accounts nobody has used for two years (everybody starts counting now).
ALTER TABLE users ADD COLUMN IF NOT EXISTS last_login_at TIMESTAMPTZ NOT NULL DEFAULT now();
