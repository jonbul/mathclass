-- Cycle 34: per-user Learn page view preference (additive only). NULL = automatic.
ALTER TABLE users ADD COLUMN IF NOT EXISTS learn_view TEXT;
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'users_learn_view_check') THEN
        ALTER TABLE users ADD CONSTRAINT users_learn_view_check CHECK (learn_view IN ('planets', 'map'));
    END IF;
END $$;
