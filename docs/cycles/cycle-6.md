# Cycle 6 — 2-star unlock, suggestions, best times

Branch `cycle-6-unlock-suggestions-times`. All text in en, es, eu, ca, gl. Unit tests for everything.
Additive migrations only. Backend writes the contract into docs/API.md FIRST, then implements.

## 1. Unlock rule: 2 stars (owner decision)
- Next skill in a world unlocks when the previous one has **≥2 stars** (≥80%). First skill of the
  next world unlocks when every skill of the previous world has ≥2 stars.
- Grandfathering: a skill the user has already practised (has any progress row / finished session)
  stays unlocked even if the new rule would lock it.
- `world_complete_<n>` badges need ≥2 stars on every skill (already-earned badges are kept).
- Finish response: `unlocked_skill_ids` follows the new rule. Frontend: locked-skill hint and the
  results screen say 80% / 2 stars are needed (5 languages); results show "Get 2 stars to unlock
  the next skill" when the session got 1 star.

## 2. Suggestions
- `POST /api/suggestions` `{text}` (auth; 10–1000 chars after trim; max 5 pending per user → 429
  `rate_limited` or 400 — document). Stores user, text, locale (user's), status `pending`,
  created_at.
- `GET /api/suggestions/mine` → own suggestions newest first:
  `[{id,text,status:"pending|accepted|rejected",reason|null,created_at,reviewed_at|null}]`.
- Admin: `GET /api/admin/suggestions?status=pending|accepted|rejected|all` (includes username,
  locale) and `PATCH /api/admin/suggestions/{id}` `{status:"accepted"|"rejected", reason?}` —
  `reason` **required** (non-empty) when rejecting; optional note when accepting. Non-admin → 403.
- Suggestions are never visible to other users (not chat).
- Frontend: "Suggestions" page (link in profile and footer) with a form (character counter) and the
  list of own suggestions with status chips and the rejection reason. /claude page gets a
  "Suggestions" section: counts by status + list with accept/reject (reason textarea required for
  reject).

## 3. Best time per skill
- Server measures duration = finished_at − started_at of the session (server clock). Store per
  user+skill the best (lowest) duration among finished sessions with **≥1 star** (any session that
  passes 60%) — keep as `best_time_ms`. Backfill from existing finished sessions.
- Curriculum skill gains `best_time_ms: number|null`. Finish response gains
  `duration_ms` and `new_record: bool` (true when this session set a new best; false on the first
  qualifying time? → true on first too, document).
- Frontend: show best time on each skill (map node detail/tooltip and the practice start/results),
  format mm:ss (locale-aware), "New record!" celebration on results.

## Cycle-5 QA leftovers
- Frontend: after closing the new-badges dialog, focus the results heading (or main results button)
  when the opener is gone; dialog with many badges opens scrolled to the top
  (`focus({preventScroll:true})`, scrollTop 0, sticky actions); hide the Badges tab bubble when the
  count is 0.
- Backend: JSON body validation errors return a short stable message (no serde internals), e.g.
  "Invalid request body" plus the field name when known.
