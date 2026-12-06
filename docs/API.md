# MathClass API contract (v1)

Base path: `/api`. JSON in/out. Errors always: `{"error": "<code>", "message": "<human text>"}`.

Error codes: `validation_error` (400), `invalid_credentials` (401), `unauthorized` (401),
`password_change_required` (403), `forbidden` (403), `not_found` (404),
`method_not_allowed` (405), `email_taken` / `username_taken` (409), `payload_too_large` (413),
`rate_limited` (429), `internal` (500). Framework-generated errors (wrong method, body too large,
…) use the same JSON shape.

Invalid JSON bodies (since cycle 6) → 400 `validation_error` with a short, stable `message`
(never parser internals):
- not JSON / syntax error / wrong top-level type → `"Invalid request body"`;
- a required field is missing → `"Invalid request body: missing field \"<name>\""`;
- a field has the wrong type or value → `"Invalid request body: invalid field \"<name>\""`
  (`<name>` is the JSON path, e.g. `show_on_leaderboard`);
- missing/other `Content-Type` → `"Invalid request body: expected Content-Type: application/json"`.

Auth uses an opaque session token in cookie `mc_session` (HttpOnly, SameSite=Lax, Secure when
`COOKIE_SECURE=true`, 30 days). The SPA always sends `credentials: "include"`.

Localized text is sent as `{"en": "...", "es": "...", "eu": "...", "ca": "...", "gl": "..."}`
(type `L10n` below). All five fields are always present and non-empty (ca = Catalan, gl = Galician).

## Health
`GET /api/health` → `{"ok": true, "version": "<APP_VERSION>"}`

## Auth
- `POST /api/auth/register` `{email, username, password, locale?}` → 201 `{user}` + cookie.
  username: 3–24 chars `[A-Za-z0-9_]`; password ≥ 8 chars; email lowercased; locale exactly
  `en|es|eu|ca|gl` (default `en` only when the field is omitted; `""`, whitespace-padded or other
  values → 400 `validation_error`; no trimming).
- `POST /api/auth/login` `{login, password}` (login = email or username) → `{user}` + cookie.
- `POST /api/auth/logout` → 204, cookie cleared.
- `GET /api/auth/me` → `{user}` or 401.
- `POST /api/auth/change-password` `{current_password, new_password}` → `{user}` (clears `must_change_password`; new ≠ current).
- `PATCH /api/me` `{locale?, show_on_leaderboard?}` → `{user}`. locale exactly `en|es|eu|ca|gl` (no
  trimming); anything else (including `""` and padded values) → 400 `validation_error`.
  `show_on_leaderboard` must be a JSON boolean (`"true"`, `1`, … → 400 `validation_error`); `null` or
  omitted fields are left unchanged. Both fields may be sent together.

`User`:
```json
{"id": 1, "username": "ana", "email": "a@b.c", "is_admin": false,
 "must_change_password": false, "locale": "eu", "xp": 120, "level": 2,
 "streak_days": 3, "show_on_leaderboard": true, "created_at": "RFC3339"}
```
`show_on_leaderboard` (since cycle 5, default `true`): when false the user is hidden from other
people's leaderboards (see Leaderboards).
While `must_change_password` is true, every endpoint except `auth/me`, `auth/logout`,
`auth/change-password`, `health` returns 403 `password_change_required`.

Level formula: `level = floor(sqrt(xp / 100)) + 1`.
Streak: days in a row (UTC) with at least one finished session that has ≥1 answered question.

## Curriculum
`GET /api/curriculum` (auth) →
```json
{"worlds": [{"id": 1, "key": "numbers", "order": 1, "title": L10n, "description": L10n,
  "unlocked": true,
  "skills": [{"id": 1, "key": "count_to_20", "order": 1, "title": L10n, "description": L10n,
              "unlocked": true, "stars": 0, "best_score": 0, "best_time_ms": 83500}]}]}
```
`best_time_ms` (since cycle 6): the user's fastest finished session on that skill that earned
**≥1 star** (score ≥60%), in milliseconds (server clock, `finished_at − started_at`); `null` when
there is none yet. Sessions finished before cycle 6 were backfilled.

Unlock rules (since cycle 6 — 2 stars = ≥80%):
- the first skill of world 1 is always unlocked;
- the next skill in a world unlocks when the previous one has **≥2 stars**;
- the first skill of the next world unlocks when **every** skill of the previous world has
  **≥2 stars** (a world without skills never blocks);
- grandfathering: a skill the user has already practised (it has a progress row or any finished
  session) stays unlocked even if the rule above would lock it. Grandfathering does not unlock
  further skills by itself: the skill after it still needs ≥2 stars on it.
- a world's `unlocked` = its first skill is unlocked.

## Practice sessions
- `POST /api/skills/{skill_id}/sessions` (auth, skill must be unlocked else 403 `forbidden`) →
```json
{"session_id": "uuid", "skill_id": 1, "total": 10,
 "questions": [{"id": "uuid", "index": 0, "kind": "numeric" | "choice",
   "input": "integer" | "decimal" | "fraction" | "ratio" | "choice",
   "prompt": L10n, "expression": "7 + 5 = ?", "choices": ["10","12","13"] | null}]}
```
  The server generates the questions (random, difficulty by skill) and keeps the answers.
  `input` (optional for clients; always sent since cycle 4) tells the UI which keys to offer:
  `integer` (digits, and `-` in world 6 where answers can be negative), `decimal` (digits + `.`/`,`),
  `fraction` (digits + `/`), `ratio` (digits + `:`), `choice` (= `kind: "choice"`).
  Expression notation: fractions `3/4`, powers `2^3`, square roots `√49`, ratios `12:8`, negative
  numbers with U+2212 `−5` (second operands in brackets: `4 × (−2)`), shaded bars `■■■□□`,
  decimals with `.` (e.g. `0.75`), percentages `25%`, euro amounts `220 €` (e.g. `220 € + 25% = ?`,
  `80 € → 60 €`). Choices may contain the same notation (`3/8`, `−5`,
  `4 < √20 < 5`).
- `POST /api/sessions/{session_id}/answer` `{question_id, answer}` →
  `{"correct": true, "correct_answer": "12", "explanation": L10n | null, "answered": 3, "correct_count": 2}`
  Answer is a string: integers, decimals (`.` or `,`), fractions `a/b` (compared by value),
  negatives (`-5` or `−5`), ratios `a:b` (positive whole numbers, compared in lowest terms, so
  `6:4` equals `3:2`). Per `input`:
  - `ratio`: must be `a:b`, else 400 `validation_error` (question not consumed);
  - `decimal`: any number without `/`, else 400;
  - `integer` / `fraction`: any number (by value), else 400;
  - `choice`: must be one of the choices, else 400.
  Some questions are flagged `lowest_terms` (server-side only, not sent): then a correct value
  must also be fully reduced — `4/6` is **wrong** for "simplify 8/12" (`2/3` is right), `6:4` is
  wrong for "simplify 12:8", and a decimal is wrong where a fraction in lowest terms is asked.
  Whole numbers count as reduced. `correct_answer` uses ASCII (`-5`, `2/3`, `0.75`, `3:2`).
  Each question can be answered once (second time → 400 `validation_error`).
- `POST /api/sessions/{session_id}/finish` →
```json
{"correct_count": 8, "total": 10, "stars": 2, "xp_gained": 80, "total_xp": 200,
 "level": 2, "level_up": false, "streak_days": 3, "unlocked_skill_ids": [5],
 "new_badges": [Badge], "duration_ms": 83500, "new_record": true}
```
  `unlocked_skill_ids`: skills that became unlocked by this finish under the 2-star rule (never
  the session's own skill); usually `[]`, e.g. a 1-star session unlocks nothing.
  `duration_ms` (since cycle 6): this session's duration, `finished_at − started_at` on the server
  clock (≥0), always present. `new_record`: `true` when this session earned ≥1 star and is
  strictly faster than the skill's previous `best_time_ms` — also `true` for the first qualifying
  time (no previous best). `false` for 0-star sessions, ties and slower sessions. The skill's
  `best_time_ms` becomes `duration_ms` whenever `new_record` is true.
  `new_badges` (since cycle 5): badges awarded by this finish (same transaction), in catalogue
  order, each with `earned_at` set and `progress: null`; usually `[]`.
  Stars: ≥60% → 1, ≥80% → 2, 100% → 3. XP: 10 per correct + 20 bonus for 3 stars; replaying a
  skill that already had 3 stars before the session gives 2 XP per correct and no bonus.
  Skill keeps the best stars/score. Finishing twice → 400.
  Finishing with 0 answered questions → `stars` 0, `xp_gained` 0; the session is marked finished
  but doesn't count for `sessions_played`, the streak or skill progress.

## Stats
`GET /api/me/stats` → `{"xp", "level", "streak_days", "stars_total", "skills_completed",
"sessions_played", "accuracy"}` (accuracy 0..1 over all answered questions).

## Badges
`GET /api/badges` (auth) → `{"badges": [Badge]}` — the whole catalogue, in a fixed display order,
earned and locked alike.

`Badge`:
```json
{"key": "streak_7", "icon": "flame", "category": "streak",
 "title": L10n, "description": L10n,
 "earned_at": "RFC3339" | null,
 "progress": {"current": 4, "target": 7} | null}
```
- `earned_at` is null while locked. `progress` is null when earned; for a locked badge it is always
  an object with `0 ≤ current < target` (current is clamped below target).
- Badges are never revoked. Backfill: at startup the server awards every badge an existing user
  already deserves (idempotent; `earned_at` = time of the backfill).

Catalogue (key → icon, category, rule; `progress.current` is shown in brackets):

| key | icon | category | earned when |
|-----|------|----------|-------------|
| `first_session` | `play` | `sessions` | 1 finished session (with ≥1 answer) [sessions played] |
| `perfect_session` | `target` | `sessions` | a session with every question right, 10/10 [best correct answers in one session, target 10] |
| `sessions_10`, `sessions_50`, `sessions_200` | `sessions` | `sessions` | N sessions played [sessions played] |
| `streak_3`, `streak_7`, `streak_30` | `flame` | `streak` | a streak of N days (best ever) [current streak] |
| `stars_10`, `stars_50`, `stars_100` | `star` | `stars` | N stars in total (sum of best stars per skill) [stars total] |
| `world_complete_1` … `world_complete_6` | `globe` | `worlds` | ≥2 stars on every skill of world N (curriculum order; since cycle 6, was ≥1) [skills with ≥2 stars in that world] |
| `mastery_world_1` … `mastery_world_6` | `crown` | `mastery` | 3 stars on every skill of world N [skills with 3 stars in that world] |
| `level_5`, `level_10`, `level_20` | `level` | `level` | reach level N [current level] |

Icon keys are a closed set: `play`, `target`, `sessions`, `flame`, `star`, `globe`, `crown`, `level`
(the frontend draws them; the same icon may appear with different numbers/colours). Categories:
`sessions`, `streak`, `stars`, `worlds`, `mastery`, `level`. New badges may be appended later;
clients must tolerate unknown keys/icons/categories.

## Leaderboards
`GET /api/leaderboard?period=week|all` (auth; `period` defaults to `week` when omitted; any other
value → 400 `validation_error`) →
```json
{"period": "week",
 "week_start": "2026-11-30T00:00:00+01:00", "week_end": "2026-12-07T00:00:00+01:00",
 "entries": [{"rank": 1, "username": "ana", "level": 4, "xp": 340}],
 "me": {"rank": 12, "xp": 90} | null}
```
- `week`: XP earned from `week_start` (Monday 00:00 Europe/Madrid, ISO week, DST-aware; offset
  `+01:00` or `+02:00`) up to `week_end` (next Monday 00:00 Madrid = when the week resets; use it
  for the countdown). `week_start`/`week_end` are omitted for `period: "all"`.
- `all`: all-time XP (= the user's total `xp`).
- `entries`: top 50, ordered by `xp` desc, then username (case-insensitive). `level` is the user's
  overall level (from total XP), `xp` is the XP in the period. Ties share the rank and the next
  rank skips (competition ranking: 1, 2, 2, 4). Users with 0 XP in the period, admin accounts and
  users with `show_on_leaderboard: false` never appear in `entries` (not even in their own list).
- `me`: the caller's rank and period XP, computed as if listed (rank = 1 + number of listed users
  with more XP), so it is also present when the caller is hidden or outside the top 50. `null`
  when the caller has 0 XP in the period or is an admin.
- XP history: every finish records an XP event (amount = `xp_gained`, time = finish time); existing
  finished sessions were backfilled from `practice_sessions` (idempotent).
- Only username, level and numbers of other users are exposed (no ids, no emails).

## Suggestions
Private feedback from a user to the admins (not chat: never visible to other users).

`Suggestion`:
```json
{"id": 7, "text": "More fraction games please", "status": "pending",
 "reason": null, "created_at": "RFC3339", "reviewed_at": null}
```
`status`: `pending` | `accepted` | `rejected`. `reason`: the admin's note (always set when
`rejected`, optional when `accepted`, `null` while `pending`). `reviewed_at`: time of the last
review, `null` while pending.

- `POST /api/suggestions` (auth) `{"text": "..."}` → 201 `{"suggestion": Suggestion}`.
  `text` is trimmed; it must be a string of 10–1000 characters (Unicode characters, after
  trimming) without control characters other than newline/tab → else 400 `validation_error`.
  Stored with the user's current `locale` and `status: "pending"`.
  A user may have at most **5 pending** suggestions: the 6th → 429 `rate_limited`
  (`message`: "you already have 5 pending suggestions; wait until they are reviewed").
- `GET /api/suggestions/mine` (auth) → `[Suggestion]` (bare array): the caller's own suggestions,
  newest first (by `created_at`, then `id`), at most 100.

Admin only (`is_admin`, else 403 `forbidden`):
- `GET /api/admin/suggestions?status=pending|accepted|rejected|all` (`status` defaults to `all`
  when omitted; any other value → 400 `validation_error`) →
```json
{"counts": {"pending": 3, "accepted": 10, "rejected": 2},
 "suggestions": [{"id": 7, "text": "...", "status": "pending", "reason": null,
   "created_at": "RFC3339", "reviewed_at": null, "username": "ana", "locale": "eu"}]}
```
  `suggestions` = `AdminSuggestion` (= `Suggestion` + `username` + `locale` = the user's locale
  when submitting), newest first, at most 500, filtered by `status`; `counts` always covers all
  suggestions (unfiltered).
- `PATCH /api/admin/suggestions/{id}` `{"status": "accepted" | "rejected", "reason"?: string | null}`
  → `{"suggestion": AdminSuggestion}`. `reason` is trimmed, at most 1000 characters; it is
  **required** (non-empty after trimming) when rejecting → else 400 `validation_error`; optional
  when accepting (empty/omitted → `null`). Sets `reviewed_at` to now. An already reviewed
  suggestion may be reviewed again (the new status/reason replace the old ones); it can't go back
  to `pending` (`status` other than accepted/rejected → 400). Unknown or non-numeric id → 404
  `not_found`.

## Claude status (admin only — `is_admin`, else 403)
- `GET /api/claude/status` →
  `{"status": Status, "history": [HistoryEntry], "plans": [Plan], "control": Control}`
- `POST /api/claude/control` `{"action": "stop_after_current" | "resume"}` → `{"control": Control}`

Data comes from JSON files in `CLAUDE_STATE_DIR` (written by the Manager agent; backend only
writes `control.json`). Missing/invalid files → sensible empty defaults, never 500.
```
status.json   Status = {"state": "planning|developing|testing|fixing|deploying|idle|paused",
                        "cycle": 1, "current_task": {"title","description","branch","started_at"} | null,
                        "agents": {"manager"|"frontend"|"backend"|"tester":
                                   {"state": "working|waiting|idle", "task": "...", "updated_at"}},
                        "updated_at": "RFC3339"}
history.json  [{"cycle","title","summary","branch","commit","merged_at","qa_rounds"}]  (newest first)
plans.json    [{"id","title","description","priority": "high|medium|low",
                "status": "planned|in_progress|done"}]
control.json  {"stop_requested": false, "updated_at": "RFC3339", "updated_by": "jonbul"}
```
