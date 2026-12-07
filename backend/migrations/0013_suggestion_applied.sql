-- Cycle 19: suggestion status "applied" + author status-change notices (additive only; every
-- existing row keeps its status, text, reason and timestamps).

-- Allow the new final status `applied` (the inline CHECK of 0004 is named
-- suggestions_status_check by Postgres; replaced, never narrowed).
ALTER TABLE suggestions DROP CONSTRAINT IF EXISTS suggestions_status_check;
ALTER TABLE suggestions ADD CONSTRAINT suggestions_status_check
    CHECK (status IN ('pending', 'accepted', 'rejected', 'applied'));

-- When it was marked applied and the MathClass version it shipped in (NULL unless applied).
ALTER TABLE suggestions ADD COLUMN IF NOT EXISTS applied_at TIMESTAMPTZ;
ALTER TABLE suggestions ADD COLUMN IF NOT EXISTS applied_version TEXT;

-- The last status the author has seen (NULL = none yet). A non-pending status different from
-- this one is shown to the author once (GET /api/suggestions/unseen).
ALTER TABLE suggestions ADD COLUMN IF NOT EXISTS author_seen_status TEXT;

-- Reviews made before this cycle count as already seen (no flood of old notices). Only the new
-- column is written.
UPDATE suggestions SET author_seen_status = status
    WHERE status <> 'pending' AND author_seen_status IS NULL;
