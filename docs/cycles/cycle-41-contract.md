# Cycle 41 contract (backend ↔ frontend): offline practice

Full contract: `docs/API.md` → "Offline practice (since cycle 41)". Short version:

## Download
`POST /api/offline/pack[?skill_id=N]` (auth, no body; 30 calls/hour/user → 429 `rate_limited`)
→ `{pack_id, issued_at, expires_at, sync_until, min_ms_per_answer, sessions: [{offline_session_id,
skill_id, total, signature, questions: [Question]}]}`.
- `Question` = same shape as the practice start response (incl. interactive fields); **no answers**.
- Skills: the current skill (`skill_id`, default = first unlocked skill with < 3 stars) + the next
  2 unlocked skills (else the previous unlocked ones). Up to 3 sessions each, ≤ ~200 KB.
- Store the whole pack (incl. `signature`) in IndexedDB. Only skills present in `sessions[]` are
  playable offline. Pack expires after 7 days (`expires_at`): don't start offline sessions after it.
- The server keeps only the 5 newest packs per user: **sync queued results before fetching a new
  pack**.

## Play offline
Same UI, no feedback; record `started_at`, `finished_at` (device clock, RFC3339) and
`answers: [{question_id, answer}]` (answer text exactly as for `/api/sessions/{id}/answer`).
A session must last ≥ `min_ms_per_answer` ms per answered question.

## Sync
`POST /api/offline/sync` `{pack_id, results: [{offline_session_id, signature, started_at,
finished_at, answers}]}` — one request per pack, 1–9 results.
- 404 `not_found` → the pack is gone/unknown: drop its queued results.
- 400 → client bug: drop. 401/429/5xx/network → keep and retry later (backoff).
- 200 `{results: [{offline_session_id, status: "credited"|"rejected", error, session_id,
  skill_id, credited_at, backdated, result}]}`:
  - `credited`: `result` = the normal finish response (stars, xp_gained, streak_days,
    unlocked_skill_ids, new_badges, weekly_*, new_cosmetics, …) + `credited_on`. Toast
    "You got {correct_count}/{total} in {skill} — {stars} stars!", review via
    `GET /api/sessions/{session_id}/review`.
  - `rejected` (`already_synced`, `unknown_session`, `bad_signature`, `expired`,
    `implausible_timing`, `invalid_answers`): nothing credited; drop it from the queue
    (`already_synced` still carries `session_id` for the review).
- Each offline session is credited exactly once, even if two syncs race.
- Credited at `finished_at` when it is ≤ 7 days old (streak/weekly goal count that UTC day),
  else at sync time. Offline sessions never set a best time (`new_record: false`).

## Server config
`OFFLINE_PACK_SECRET` (optional, ≥ 32 chars; default derived from `DATABASE_URL`).
`RATE_LIMIT_OFFLINE_PACK_MAX` / `_WINDOW_SECS` (optional, default 30 / 3600).
