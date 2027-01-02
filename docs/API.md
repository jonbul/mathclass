# MathClass API contract (v1)

Base path: `/api`. JSON in/out. Errors always: `{"error": "<code>", "message": "<human text>"}`.

Error codes: `validation_error` (400), `invalid_credentials` (401), `unauthorized` (401),
`password_change_required` (403), `forbidden` (403), `not_found` (404),
`method_not_allowed` (405), `email_taken` / `username_taken` (409), `payload_too_large` (413),
`rate_limited` (429), `internal` (500). Friends (since cycle 8): `cannot_friend_self` (400),
`already_friends` (409), `request_pending` (409), `too_many_pending` (429, since cycle 9: the
20-pending-outgoing limit; cancel a sent request instead of waiting). World exams (since cycle 11):
`exam_not_needed` (409), `exam_in_progress` (409, extra fields `exam_id`, `world_key`),
`exam_expired` (409), `exam_cooldown` (429, extra field `retry_at`) — see "World exams".
Duels (since cycle 12): `not_friends` (403), `duel_skill_locked` (409, extra field `locked_for`),
`duel_exists` (409, extra field `duel_id`), `duel_wrong_state` (409), `duel_expired` (409),
`already_reacted` (409), `too_many_duels` (429, extra field `limit_for`) — see "Duels".
Daily challenge (since cycle 14): `daily_done` (409), `daily_expired` (409) — see "Daily challenge".
Your data (since cycle 15): `admin_cannot_delete` (403), `confirm_mismatch` (400) — see "Your data".
Password reset (since cycle 47): `admin_cannot_reset` (403) — see "Password reset".
Mistakes practice (since cycle 16): `no_mistakes` (409) — see "Mistakes practice".
Suggestions (since cycle 19): `suggestion_wrong_state` (409) — see "Suggestions".
Answers (since cycle 31): `question_mismatch` (409, extra field `current_index`) — see "Answer
question index".
Interactive questions (since cycle 21): `invalid_answer` (400) — a malformed answer to a `match`,
`order` or `number_line` question (the question stays unanswered) — see "Interactive questions".
Classroom (since cycle 33): `limit_reached` (409, extra fields `limit`, `max`), `own_class` (409),
`already_member` (409), `class_archived` (409), `assignment_exists` (409), `assignment_closed`
(409) — see "Classroom".
Live Match (since cycle 51): `live_room_open` (409, extra field `code`), `live_busy` (429); for guests
(since cycle 52) `live_not_joinable` (409, extra field `reason`), `already_logged_in` (409) — see
"Live Match".
Offline practice (since cycle 41): `POST /api/offline/sync` reports per-result errors inside a 200
(`already_synced`, `unknown_session`, `bad_signature`, `expired`, `implausible_timing`,
`invalid_answers`) — see "Offline practice".
Since cycle 16, a request whose account is deleted while it runs (it passed the session check
just before the deletion committed) gets 401 `unauthorized`, never 500.
Framework-generated errors (wrong method, body too large, …) use the same JSON shape. Some errors
carry extra fields next to `error`/`message` (documented per code); clients must ignore unknown
fields.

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

## Rate limits (configurable since cycle 22)
`429 rate_limited` limits (in-memory, per API process, sliding window). Defaults are the
production values; a deployment may override each with the env vars `<PREFIX>_MAX` (requests
per window) and `<PREFIX>_WINDOW_SECS` (whole numbers ≥ 1; unset/empty = default; an invalid
value stops the API at startup). Only test stacks change them (the CI e2e stack raises them).

| Prefix | Default | Counted per |
|--------|---------|-------------|
| `RATE_LIMIT_LOGIN` | 10 / 60 s | IP + login name (`POST /api/auth/login`); user for `POST /api/auth/change-password` |
| `RATE_LIMIT_LOGIN_FAILURES` | 100 / 600 s | IP, any login name; only failed logins count (`POST /api/auth/login`) |
| `RATE_LIMIT_REGISTER` | 40 / 600 s | IP (`POST /api/auth/register`; 10 / 60 s before cycle 51: a class signs up from one Wi-Fi) |
| `RATE_LIMIT_FRIEND_REQUESTS` | 30 / 3600 s | user (`POST /api/friends/requests`, every call counts) |
| `RATE_LIMIT_DELETE_ACCOUNT` | 5 / 900 s | user (`DELETE /api/me`, every call counts) |
| `RATE_LIMIT_EXPORT` | 10 / 600 s | user (`GET /api/me/export`) |
| `RATE_LIMIT_CLASS_JOIN` | 10 / 600 s | user (`POST /api/classes/preview` and `POST /api/classes/join`, every call counts; since cycle 33) |
| `RATE_LIMIT_CLASS_WRITES` | 30 / 3600 s | teacher (create / rename / new code / archive a class, remove a pupil; every call counts; since cycle 33) |
| `RATE_LIMIT_ASSIGNMENTS` | 60 / 3600 s | teacher (create / close an assignment; every call counts; since cycle 33) |
| `RATE_LIMIT_WORKSHEETS` | 60 / 600 s | user (`GET /api/skills/{id}/worksheet`, every call counts; since cycle 38) |
| `RATE_LIMIT_OFFLINE_PACK` | 30 / 3600 s | user (`POST /api/offline/pack`, every call counts; since cycle 41) |
| `RATE_LIMIT_PASSWORD_RESET` | 20 / 600 s | administrator and endpoint (`POST /api/admin/users/find`, `POST /api/admin/users/reset-password`; since cycle 47) |
| `RATE_LIMIT_LIVE_JOIN` | 60 / 60 s | user (`GET /api/live/{code}` and opening `/api/live/{code}/ws`, together; since cycle 51); for guests, sockets per guest token (since cycle 52) |
| `RATE_LIMIT_LIVE_CREATE` | 20 / 3600 s | user (`POST /api/live`, every call counts; since cycle 51) |
| `RATE_LIMIT_LIVE_GUEST_LOOKUP` | 120 / 60 s | IP (`GET /api/live/{code}` without a session, also unknown codes; since cycle 52) |
| `RATE_LIMIT_LIVE_GUEST_JOIN` | 90 / 600 s | IP (`POST /api/live/{code}/guest`, also unknown codes; one that keeps its token (200) doesn't count; since cycle 52) |
| `RATE_LIMIT_LIVE_OPEN` | 30 / 60 s | user (`GET /api/live/open`; since cycle 55) |

## Health
`GET /api/health` → `{"ok": true, "version": "<APP_VERSION>", "live_matches": 0}`. `live_matches`
(since cycle 51) = Live Matches being played now (not lobbies or results).

## Auth
- `POST /api/auth/register` `{email, username, password, locale?, age?}` → 201 `{user}` + cookie (`age`: see "Age and data retention").
  username: 3–24 chars `[A-Za-z0-9_]`; since cycle 35 a NEW username also goes through the
  class-name rude-word filter (accents/leetspeak folded, digits and `_` ignored as separators,
  Scunthorpe allowlist): e.g. `fuck_you`, `puta_99`, `k4k4`, `f_u_c_k`, `MIERDA` are rejected with
  400 `validation_error` whose `message` is exactly `USERNAME_BLOCKED` (the frontend shows a
  translated "choose another username"); `ana`, `sexto_b`, `Escunthorpe` are fine. Existing users
  are unaffected (no migration) and lookups by username (friends, teacher add-pupil) are NOT
  filtered. There is no username-change endpoint. password ≥ 8 chars; email lowercased; locale exactly
  `en|es|eu|ca|gl` (default `en` only when the field is omitted; `""`, whitespace-padded or other
  values → 400 `validation_error`; no trimming).
- `POST /api/auth/login` `{login, password}` (login = email or username) → `{user}` + cookie.
- `POST /api/auth/logout` → 204, cookie cleared.
- `GET /api/auth/me` → `{user}` or 401.
- `POST /api/auth/change-password` `{current_password, new_password}` → `{user}` (clears `must_change_password`; new ≠ current).
  The current password may be a temporary one (cycle 47, "Password reset") that has not expired.
- `PATCH /api/me` `{locale?, show_on_leaderboard?, theme?, age?}` → `{user}`. locale exactly `en|es|eu|ca|gl` (no
  trimming); anything else (including `""` and padded values) → 400 `validation_error`.
  `show_on_leaderboard` must be a JSON boolean (`"true"`, `1`, … → 400 `validation_error`).
  `theme` (since cycle 9) exactly `system|light|dark` (no trimming, case-sensitive); anything else
  (including `""`, `"Dark"`, numbers) → 400 `validation_error`. `null` or omitted fields are left
  unchanged. Any combination of fields may be sent together.
  `learn_view` (since cycle 34) exactly `"planets"|"map"` or `null`; unlike the other fields an
  explicit `null` CLEARS it back to automatic (omitted = unchanged); anything else (`""`, `"Map"`,
  numbers) → 400 `validation_error`.
  `weekly_goal` (since cycle 36): `{"kind": "sessions", "target": 3|5|7}`, `{"kind": "stars",
  "target": 5|10|20}` or `null` (clears it; omitted = unchanged) — see "Weekly goals & streak
  shields" (also for the extra response fields).
  `avatar` (since cycle 40): an `Avatar` object (all eight parts, each existing and unlocked for
  the caller) or `null` (back to the default); omitted = unchanged. Unknown part → 400
  `validation_error` `AVATAR_PART_UNKNOWN`, locked part → `AVATAR_PART_LOCKED` — see "Avatar &
  cosmetics".

`User`:
```json
{"id": 1, "username": "ana", "email": "a@b.c", "is_admin": false,
 "must_change_password": false, "locale": "eu", "xp": 120, "level": 2,
 "streak_days": 3, "show_on_leaderboard": true, "theme": "system",
 "learn_view": null,
 "created_at": "RFC3339", "incoming_friend_requests": 2, "duels_waiting": 1,
 "daily_challenge_pending": true, "is_teacher": false,
 "weekly_goal": {"kind": "sessions", "target": 3} | null,
 "weekly_progress": {"week_start": "2026-12-14", "value": 2, "reached": false},
 "streak_shields": 1, "shield_used_notice": null,
 "avatar": {"face": "tone_3", "hair": "curly", "hair_color": "brown", "eyes": "round",
            "mouth": "smile", "accessory": "none", "background": "sky", "frame": "none"}}
```
`avatar` (since cycle 40): the player's avatar, always an object (the default when none was
chosen) — see "Avatar & cosmetics". Present in every `{user}` response.
`weekly_goal`, `weekly_progress`, `streak_shields`, `shield_used_notice` (since cycle 36): see
"Weekly goals & streak shields". Present in every `{user}` response.
`is_teacher` (since cycle 33): the admin made this user a teacher (see "Classroom"); the client
shows the "My classes" page only when it is true. Present in every `{user}` response.
`daily_challenge_pending` (since cycle 14): `true` while today's (Europe/Madrid day) daily
challenge is not done — not started or in progress — for the header/nav dot; present in every
`{user}` response (see "Daily challenge").
`duels_waiting` (since cycle 12): number of open duels waiting for the user to act (a challenge
to answer, or a duel to play/resume; see `Duel.action` in "Duels") — for the Friends tab badge;
present in every `{user}` response.
`incoming_friend_requests` (since cycle 8): number of pending friend requests the user has
received (for a nav badge); present in every `{user}` response (register, login, auth/me,
change-password, PATCH /me).
`show_on_leaderboard` (since cycle 5; default `false` for accounts made since cycle 57, `true` before): when false the user is hidden from other
people's leaderboards (see Leaderboards).
`learn_view` (since cycle 34, default `null`): preferred Learn page view, `"planets"`, `"map"` or
`null` (automatic: the client picks). Present in every `{user}` response and in the account
export `profile`.
`theme` (since cycle 9, default `"system"`): UI color theme, one of `"system"` (follow the OS
`prefers-color-scheme`), `"light"`, `"dark"`. Stored per user; present in every `{user}` response.
While `must_change_password` is true, every endpoint except `auth/me`, `auth/logout`,
`auth/change-password`, `health` returns 403 `password_change_required`.

Level formula: `level = floor(sqrt(xp / 100)) + 1`.
Streak: days in a row (UTC) with at least one finished session that has ≥1 answered question
(practice or, since cycle 16, "Fix my mistakes" sessions).
Since cycle 36 streak shields can bridge missed days (see "Weekly goals & streak shields"); a
player without shields sees no change.

## Your data (since cycle 15)
- `DELETE /api/me` (auth) `{password, confirm}` → **204** (no body) + cookie cleared
  (`Set-Cookie: mc_session=; Max-Age=0`).
  `confirm` must be the account's username (compared case-insensitively, no trimming).
  Checks, in this order:
  1. body: both fields required strings (else 400 `validation_error`, see "Invalid JSON bodies");
     while `must_change_password` is true → 403 `password_change_required` (like every endpoint);
  2. the admin account (`is_admin`) can never be deleted → 403 `admin_cannot_delete`;
  3. rate limit: 5 attempts per 15 minutes per user (every call counts) → 429 `rate_limited`;
  4. `confirm` ≠ username → 400 `confirm_mismatch`;
  5. wrong password → 401 `invalid_credentials` (the session stays valid).
  On success, in **one transaction**, the user and **all** their data are removed: login
  sessions (every device is logged out), skill progress, lesson views, practice sessions and
  their answers, XP history (the user leaves every leaderboard), badges, world exams and world
  unlocks, daily challenges, suggestions (deleted, not anonymised), friend requests sent and
  received, friendships (the user disappears from friends' lists), and **every duel the user
  took part in, in any state** (with its questions, answers, plays and reactions): the opponent
  keeps no "deleted player" entry — the duel vanishes from their list and their duel stats /
  head-to-head drop it (badges already earned stay). Since cycle 24 also the content-update
  state (notices seen, new worlds/skills opened). Since cycle 33 also every class membership
  (the user leaves every class at once and disappears from the teachers' views) and, for a
  teacher, **every class they own** (active or archived) with its assignments and memberships
  (its pupils simply are no longer in that class). Since cycle 36 also the weekly goal, the
  streak shields and the weekly goal history. Since cycle 40 also the avatar and the recorded
  cosmetic unlocks. Since cycle 41 also every offline pack with its sessions and questions. Since
  cycle 51 also the user's results in live matches. Other users' XP, stars and badges are not
  changed. Afterwards the username and the email can be registered again; the old session
  cookie returns 401.
- `GET /api/me/export` (auth, also admin) → 200 JSON download of the caller's own data, with
  headers `Content-Type: application/json`, `Content-Disposition: attachment;
  filename="mathclass-<username>-<YYYY-MM-DD>.json"` (UTC date) and `Cache-Control: no-store`.
  Rate limit: 10 exports per 10 minutes per user → 429 `rate_limited`. Never contains the
  password hash, session tokens, other users' ids/emails/progress, or another user's duel
  result before the duel is finished. Shape (lists oldest first; timestamps RFC3339, `day`/dates
  `YYYY-MM-DD`; unknown fields may be added later):
```json
{"format": "mathclass-export", "version": 1, "exported_at": "RFC3339",
 "profile": {"id": 7, "username": "ana", "email": "a@b.c", "is_admin": false, "locale": "eu",
   "theme": "system", "learn_view": null, "show_on_leaderboard": true, "xp": 120, "level": 2,
   "streak_days": 3, "last_active_date": "2026-12-01" | null, "created_at": "RFC3339", "is_teacher": false},
 "login_sessions": [{"created_at": "RFC3339", "expires_at": "RFC3339"}],
 "progress": [{"skill_key": "add_within_100", "world_key": "addition_subtraction", "stars": 2,
   "best_score": 90, "best_time_ms": 83500 | null, "updated_at": "RFC3339"}],
 "lessons_seen": [{"skill_key": "add_within_100", "seen_at": "RFC3339"}],
 "world_unlocks": [{"world_key": "fractions_decimals", "unlocked_at": "RFC3339"}],
 "badges": [{"key": "first_session", "earned_at": "RFC3339"}],
 "sessions": {"total": 12, "finished": 10, "answered": 95, "correct": 80,
   "list": [{"skill_key": "add_within_100", "started_at": "RFC3339",
     "finished_at": "RFC3339" | null, "total": 10, "correct_count": 9 | null,
     "stars": 3 | null, "xp_gained": 30 | null, "kind": "practice" | "mistakes"}]},
 "mistakes_fixed": [{"skill_key": "add_within_100", "code": "forgot_carry" | null,
   "fixed_at": "RFC3339"}],
 "xp_history": [{"amount": 30, "source": "practice" | "daily" | "weekly_goal" | "other", "created_at": "RFC3339"}],
 "friends": [{"username": "bea", "since": "RFC3339"}],
 "friend_requests": {"sent": [{"username": "carl", "created_at": "RFC3339"}],
   "received": [{"username": "dani", "created_at": "RFC3339"}]},
 "duels": [{"skill_key": "add_within_100", "role": "challenger" | "challenged",
   "opponent": "bea", "status": "pending|active|finished|declined|cancelled|expired",
   "end_reason": "played|forfeit|declined|cancelled|unfriended|expired" | null,
   "outcome": "won" | "lost" | "draw" | null, "created_at": "RFC3339", "ended_at": "RFC3339" | null,
   "total": 8, "my_play": {"started_at": "RFC3339", "finished_at": "RFC3339" | null,
     "correct_count": 7 | null, "duration_ms": 61000 | null} | null,
   "opponent_play": {"correct_count": 6 | null, "duration_ms": 65000 | null} | null,
   "my_reaction": "well_played" | "good_game" | "rematch" | null}],
 "exams": [{"world_key": "fractions_decimals", "started_at": "RFC3339",
   "finished_at": "RFC3339" | null, "total": 12, "correct_count": 12 | null,
   "passed": true | null, "expired": false}],
 "daily_challenges": [{"day": "2026-12-01", "started_at": "RFC3339",
   "finished_at": "RFC3339" | null, "total": 8, "correct_count": 7 | null, "completed": true,
   "expired": false, "xp_gained": 50 | null}],
 "suggestions": [{"text": "…", "locale": "es", "status": "pending|accepted|rejected|applied",
   "reason": "…" | null, "created_at": "RFC3339", "reviewed_at": "RFC3339" | null,
   "applied_at": "RFC3339" | null, "applied_version": "a1b2c3d" | null}],
 "content_updates": {"seen": [{"id": "2026-12-world-12", "seen_at": "RFC3339"}],
   "opened": [{"kind": "world" | "skill", "key": "statistics", "opened_at": "RFC3339"}]},
 "classes": {"joined": [{"name": "5B Maths", "teacher": "mrs_smith", "joined_at": "RFC3339"}],
   "assignments": [{"class_name": "5B Maths", "kind": "skill" | "exam",
     "skill_key": "add_within_100" | null, "world_key": "addition_subtraction",
     "due_date": "2026-12-20" | null, "created_at": "RFC3339", "closed_at": "RFC3339" | null,
     "status": "not_started" | "in_progress" | "done"}],
   "teaching": [{"name": "5B Maths", "created_at": "RFC3339", "archived_at": "RFC3339" | null,
     "pupils": 24, "assignments": 7}]},
 "weekly_goals": {"goal": {"kind": "sessions", "target": 3} | null, "streak_shields": 1,
   "shield_used_notice": null,
   "weeks": [{"week_start": "2026-12-07", "sessions": 5, "stars": 3,
     "goal": {"kind": "sessions", "target": 3} | null, "reached_at": "RFC3339" | null,
     "bonus_xp": 30}]},
 "avatar": {"avatar": Avatar, "is_default": false,
   "unlocked": [{"id": "crown", "announced_at": "RFC3339"}]},
 "offline_sessions": [{"skill_key": "add_within_100", "issued_at": "RFC3339",
   "expires_at": "RFC3339", "synced_at": "RFC3339" | null, "credited_at": "RFC3339" | null}],
 "live_matches": [{"started_at": "RFC3339", "finished_at": "RFC3339",
   "skill_keys": ["add_within_100"], "questions": 10, "rounds_played": 10,
   "pace": "quick" | "normal" | "notebook", "sudden_death": false, "players": 12, "score": 23,
   "position": 2 | null, "winner": false}]}
```
  Since cycle 51: `live_matches` = every finished Live Match of the caller, oldest first, with only
  their own result (`players` is how many players with an account are stored: guests are not, though `position`
  counts them; nobody is named).
  Since cycle 41: `offline_sessions` (every offline session issued to the caller and still stored,
  oldest first; a credited one also appears in `sessions.list` with `"offline": true`) and
  `sessions.list[].offline` (`true` for sessions credited from an offline pack).
  Since cycle 40: `avatar` (see "Avatar & cosmetics").
  Since cycle 36: `weekly_goals` (see "Weekly goals & streak shields") and the XP source
  `"weekly_goal"`.
  Since cycle 33: `profile.is_teacher`, and `classes` = the caller's class data (see
  "Classroom"): `joined` = the classes the caller is a pupil of (class name + teacher username
  only), `assignments` = every assignment (open and closed) of those classes with the caller's
  own status, `teaching` = the classes the caller owns as a teacher with **counts only** (no
  pupil names or data). Oldest first.
  Since cycle 24: `content_updates` = the caller's content-update state (see "Content updates"):
  the notices marked seen and the new worlds/skills opened, oldest first.
  `duels`: only the opponent's **username** is shared; `outcome` (from the caller's side) and
  `opponent_play` are `null` unless `status` is `finished`. `opponent_play` never has
  timestamps or answers; the opponent's reaction is not exported. `suggestions` never names the
  reviewer. `friends`/`friend_requests` carry usernames only.
  Since cycle 19: `suggestions[].applied_at` / `applied_version` (see "Suggestions").
  Since cycle 16: `sessions.list[].kind` (`"mistakes"` for "Fix my mistakes" sessions, whose
  `skill_key` is the skill of the session's first topic; `sessions.total/finished/answered/correct`
  count both kinds), and `mistakes_fixed` (every topic fix, oldest first; see "Mistakes
  practice"). Before collecting the data the export closes the caller's due duels, expired world
  exams and expired daily challenges (exactly like opening those pages would), so their
  `status`/`finished_at`/`expired`/`xp_gained` are final, never "still running" past the deadline.

## Answer question index (since cycle 31)
Every answer endpoint — `POST /api/sessions/{id}/answer` (practice and mistakes sessions),
`POST /api/exams/{id}/answer`, `POST /api/daily-challenge/{id}/answer` and
`POST /api/duels/{id}/answer` — accepts an optional extra body field `question_index` (integer):
the `index` of the question the client is showing and the answer was written for.
- Omitted or `null` → exactly as before (backward compatible; nothing is checked).
- When present it is compared with the stored `idx` of the question `question_id` (checked right
  after the question is found, **before** the answer is validated or consumed). A different value →
  409 `question_mismatch`:
  `{"error": "question_mismatch", "message": "…", "current_index": 4}`. `current_index` is the
  `idx` of the first question the caller has not answered yet (`null` when every question is
  answered). The question is **not** consumed and nothing changes: the client must reload the
  session state (the questions come from the `start` response; the answered ones from the
  `review` endpoint or the counts in the last answer) and show question `current_index` instead of a
  generic validation error.
- A `question_index` that is not an integer → 400 `validation_error` as any bad body.
- Order of errors: auth, unknown/finished/expired container (404 / 400 / 409 as documented for
  each endpoint), unknown question (404), **`question_mismatch`**, already answered (400),
  malformed answer (400).

## Curriculum
`GET /api/curriculum` (auth) →
```json
{"worlds": [{"id": 1, "key": "numbers", "order": 1, "title": L10n, "description": L10n,
  "unlocked": true, "unlocked_by_exam": false, "exam": ExamStatus,
  "skills": [{"id": 1, "key": "count_to_20", "order": 1, "title": L10n, "description": L10n,
              "unlocked": true, "stars": 0, "best_score": 0, "best_time_ms": 83500,
              "lesson_seen": false, "is_new": false}],
  "is_new": false}]}
```
`is_new` (since cycle 24, worlds and skills, always present): `true` while the world/skill
belongs to a content update (see "Content updates") that is still new for the caller — show a
"New" badge (text, not colour only). Rules: the update was released after the user registered,
less than **30 days** ago, and the player has not opened it yet. A **skill** counts as opened
once the player opens its lesson (`GET /api/skills/{id}/lesson` or `POST …/lesson/seen`; since
cycle 41 not `GET …/lesson?prefetch=1`, the app saving the lesson for offline use) or starts
a practice session on it (`POST /api/skills/{id}/sessions`), or the client reports it with
`POST /api/content-updates/opened`. A **world** counts as opened when any of its skills is opened
or the client reports the world opened. Never goes back to `true`. Locked skills can be `is_new`
too (the badge may be shown on a locked node). Users who registered after the release never get
`is_new: true` for it (everything is new to them).
`best_time_ms` (since cycle 6): the user's fastest finished session on that skill that earned
**≥1 star** (score ≥60%), in milliseconds (server clock, `finished_at − started_at`); `null` when
there is none yet. Sessions finished before cycle 6 were backfilled.
`lesson_seen` (since cycle 7): per user; `true` once the user has called
`POST /api/skills/{id}/lesson/seen` for that skill (never goes back to `false`). The SPA opens the
lesson automatically before the first practice of a skill while it is `false`.

`unlocked_by_exam` (since cycle 11): `true` when the user passed this world's skip exam (then every
skill of the world is unlocked). **Since cycle 31 the same flag means the world was _skipped_ by its
own exam** (the same stored fact; the field name and meaning "passed this world's exam" do not
change, only what the pass does: it also opens the next world, see the unlock rules). `exam` (since
cycle 11): the world's skip-exam status, the same `ExamStatus` object as
`GET /api/worlds/{key}/exam` (see "World exams"); **since cycle 31 world 1 has an exam too**
(`has_exam: true` for every world).

Unlock rules (since cycle 6 — 2 stars = ≥80%; exam rule since cycle 11):
- the first skill of world 1 is always unlocked;
- **every** skill of a world whose skip exam the user passed is unlocked (stars stay as they are,
  usually 0 — the player can still practise them and earn stars);
- since cycle 31 a world **skipped** by its own exam also counts as completed for the next world:
  the first skill of the next world is unlocked exactly as if every skill of the skipped world had
  ≥2 stars (the world after that still follows the normal rule). Old passes (`world_unlocks` rows
  from before cycle 31, which unlocked only that world) are read with the new rule automatically:
  the next world opens for those users too (only more is unlocked, never less);
- the next skill in a world unlocks when the previous one has **≥2 stars** (or the world was
  unlocked by exam, see above);
- the first skill of the next world unlocks when **every** skill of the previous world has
  **≥2 stars** (a world without skills never blocks) **or** the previous world was skipped by its
  own exam (since cycle 31; before it, the rule was "or the next world's own exam was passed" — now
  an exam skips *its own* world and opens the one after). A skip never gives stars: they stay 0
  until the player practises;
- grandfathering: a skill the user has already practised (it has a progress row or any finished
  session) stays unlocked even if the rule above would lock it. Grandfathering does not unlock
  further skills by itself: the skill after it still needs ≥2 stars on it.
- **extra skills** (since cycle 26): skills appended to a world after that world was released —
  `money_change` (world 2), `time_clock` (world 3), `measurement_units` (world 5), `sequences`
  (world 7), `transformations` (world 8) — unlock like any other skill (after the previous skill
  of their world has ≥2 stars, or by the world's exam), but they do **not** count for opening the
  next world: "every skill of the previous world" above means every skill except these. So a
  player who had already opened world N+1 keeps it open, and new players are not forced through
  them (they stay on the map as normal nodes with stars, best times and badges). Badges
  `world_complete_<n>` / `mastery_world_<n>` do count them (a badge already earned stays earned).
- **inserted skills** (since cycle 37): `triangle_angle_sum` (world 8) sits in the middle of its
  world, right after `angles` and before `pythagoras`. It is an extra skill too, and gates
  **nothing**: it unlocks when `angles` has ≥2 stars (or by the world 8 exam, or grandfathered),
  and the skill after it (`pythagoras`) still unlocks from `angles` ≥2 stars, whatever the stars
  on `triangle_angle_sum`; it does not count for opening world 9 either. In general: the next
  skill after an extra skill unlocks from the last non-extra skill before it. So no player loses
  a skill or a world, and the client needs no rule of its own (read `unlocked`).
- **everyday word problems** (since cycle 45): `problems_add_sub` (world 2), `problems_mul_div`
  (3), `problems_fractions` (4), `problems_percent` (5), `problems_equations` (7) and
  `problems_geometry` (8), each the last skill of its world. Extra skills too: they unlock from the
  last non-extra skill of their world (≥2 stars; not from `money_change` & co.) or by its exam, and
  gate nothing. A finished world stays completed, its exam state does not change, and the next world
  stays open. World exams ask about them like any other skill.
- **linear programming** (since cycle 49): `linear_inequalities_plane`, `feasible_region` and
  `linear_programming`, the last three skills of world 17. Extra skills too: the three open together when
  `nonlinear_systems` has ≥2 stars (or by the world 17 exam) and gate nothing, not even each other. World 17
  stays completed and world 18 open for whoever had them. The world 17 exam asks about them too.
- a world's `unlocked` = its first skill is unlocked.

World keys in order (since cycle 10): `numbers`, `addition_subtraction`, `multiplication_division`,
`fractions_decimals`, `percent_ratio`, `integers_powers`, `algebra_1` (skills
`evaluate_expressions`, `simplify_like_terms`, `one_step_equations`, `two_step_equations`,
`equations_negatives_fractions`), `geometry` (skills `perimeter`, `area_rect_triangle`,
`area_circle_circumference`, `angles`, `pythagoras`, `volume_cuboid`; since cycle 37 also
`triangle_angle_sum` between `angles` and `pythagoras`), and since cycle 13
`algebra_2` (world 9, "Algebra II & functions": skills `expand_factorise`, `quadratic_equations`,
`linear_functions`, `function_values`, `simultaneous_equations`), `trigonometry` (world 10:
`trig_ratios_right_triangle`, `find_side`, `find_angle`, `special_angles`, `sine_cosine_rule`),
`calculus` (world 11, "Calculus intro": `limits_basic`, `derivative_power_rule`,
`tangent_slope`, `stationary_points`, `integral_basic`), and since cycle 24 `statistics` (world
12, "Statistics & probability": `mean_median_mode`, `range_spread`, `read_charts`, `pie_charts`,
`probability_basic`, `combined_events`). Since cycle 26 five extra skills are appended at the
**end** of existing worlds (ids, keys and order of the existing skills never change): world 2
`addition_subtraction` + `money_change` (6th skill), world 3 `multiplication_division` +
`time_clock` (6th), world 5 `percent_ratio` + `measurement_units` (6th; conversions are scale
factors, i.e. proportions), world 7 `algebra_1` + `sequences` (6th), world 8 `geometry` +
`transformations` (7th; since cycle 37 the 8th, after the inserted `triangle_angle_sum`, see
"inserted skills" above; since cycle 45 with the six everyday word problem skills at the
end of worlds 2, 3, 4, 5, 7 and 8; since cycle 49 the curriculum has 18 worlds and 113 skills). World 7 opens when every skill of world 6 has ≥2 stars,
world 8 when every skill of world 7 has, and so on: 8 → 9 → 10 → 11 → 12 → 13 (same 2-star rule;
every world from 2 on also has a skip exam). Since cycle 27: `coordinates` (world 13, "Coordinate
geometry & vectors": `distance_midpoint`, `line_equations`, `circles_plane`, `vectors_basic`,
`vector_length_dot`), appended after world 12; it opens when every skill of world 12 has ≥2 stars
(or by its own skip exam). Since cycle 28: `exp_log` (world 14, "Exponentials, logarithms &
series": `powers_exponent_rules`, `log_basics`, `exponential_equations`, `growth_decay`,
`series_sums`), appended after world 13; it opens when every skill of world 13 has ≥2 stars (or
by its own skip exam). Since cycle 29: `adv_calculus` (world 15, "Advanced calculus":
`product_quotient_rule`, `chain_rule`, `optimisation`, `area_under_curve`,
`differential_equations_intro`), appended after world 14; it opens when every skill of world 14
has ≥2 stars (or by its own skip exam). Since cycle 30: `logic_matrices` (world 16, "Logic, sets
& matrices": `sets_venn`, `logic_truth_tables`, `matrix_operations`, `matrix_multiplication`,
`determinants_systems`), appended after world 15; it opens when every skill of world 15 has ≥2
stars (or by its own skip exam). Since cycle 46: `algebra_3` (world 17, "Algebra III":
`linear_systems_three`, `ruffini_division`, `higher_degree_equations`, `biquadratic_equations`,
`rational_equations`, `irrational_equations`, `nonlinear_systems`; since cycle 49 also `linear_inequalities_plane`, `feasible_region`,
`linear_programming` at its end), appended after world 16 with the
same rule: a player who had finished the 16 worlds finds it open. Since cycle 48: `function_study` (world 18, "The
study of functions": `function_domain`, `limits_infinity`, `asymptotes`, `growth_intervals`,
`curvature_inflection`, `complete_graph`, `area_between_curves`), appended after world 17 with the same
rule.

## Content updates (since cycle 24)
Whenever a world or skills are added, players are told once ("New in MathClass: …") and the new
world/skills carry `is_new` in the curriculum until opened (see "Curriculum"). The list of
updates is fixed in the server code (later cycles only append entries).

`ContentUpdate`:
```json
{"id": "2026-12-world-12", "date": "2026-12-10", "kind": "world" | "skills",
 "world_key": "statistics", "skill_keys": ["mean_median_mode", "range_spread", "read_charts",
   "pie_charts", "probability_basic", "combined_events"],
 "skill_worlds": ["statistics", "statistics", "statistics", "statistics", "statistics",
   "statistics"],
 "title": L10n, "body": L10n}
```
`id`: stable string (≤ 64 characters). `date`: the planned release day (`YYYY-MM-DD`, display
only). `kind: "world"` = a whole new world (`world_key` = it, `skill_keys` = all its skills);
`kind: "skills"` = skills added to existing worlds (only those skills get `is_new`, never their
worlds). `skill_worlds` (since cycle 26, always present): the world key of each entry of
`skill_keys`, same length and order. A `skills` entry may span several worlds; its `world_key` is
the world of its **first** skill (`skill_worlds[0]`). `title` e.g. "New in MathClass: World 12 —
Statistics & probability", `body` one or two sentences. "Take me there": for `world`, the world
`world_key`; for `skills`, focus the node of `skill_keys[0]` in world `skill_worlds[0]` (the
first new skill in curriculum order).
Since cycle 45 the newest entry is `2026-12-word-problems` (`kind: "skills"`, `date` `2026-12-23`,
`world_key` `addition_subtraction`, `skill_keys` the six `problems_*` skills, `skill_worlds` their six
worlds; title "New in MathClass: Everyday problems").
Since cycle 37: `2026-12-triangle-angles` (`kind: "skills"`, `date`
`2026-12-17`, `world_key` `geometry`, `skill_keys` `["triangle_angle_sum"]`, `skill_worlds`
`["geometry"]`; title "New in MathClass: Angles of a triangle", the body says it is a new skill
in World 8 right after Angles). As for every `skills` entry, only the skill gets `is_new`; the
client shows the "New" badge on the skill node and on its world (planet/map) from it.
Entries so far: `2026-12-world-12` (world 12) and, since cycle 26, `2026-12-extra-skills`
(`kind: "skills"`, `date` `2026-12-11`, `world_key` `addition_subtraction`, `skill_keys`
`["money_change", "time_clock", "measurement_units", "sequences", "transformations"]`,
`skill_worlds` `["addition_subtraction", "multiplication_division", "percent_ratio",
"algebra_1", "geometry"]`; title "New in MathClass: 5 new skills", the body names the skills and
their worlds). Since cycle 27: `2026-12-world-13` (`kind: "world"`, `date` `2026-12-10`,
`world_key` `coordinates`, `skill_keys` `["distance_midpoint", "line_equations",
"circles_plane", "vectors_basic", "vector_length_dot"]`, `skill_worlds` five times
`"coordinates"`; title "New in MathClass: World 13 — Coordinate geometry & vectors"). Since
cycle 28: `2026-12-world-14` (`kind: "world"`, `date` `2026-12-10`, `world_key` `exp_log`,
`skill_keys` `["powers_exponent_rules", "log_basics", "exponential_equations", "growth_decay",
"series_sums"]`, `skill_worlds` five times `"exp_log"`; title "New in MathClass: World 14 —
Exponentials, logarithms & series"). Since cycle 29: `2026-12-world-15` (`kind: "world"`, `date`
`2026-12-10`, `world_key` `adv_calculus`, `skill_keys` `["product_quotient_rule", "chain_rule",
"optimisation", "area_under_curve", "differential_equations_intro"]`, `skill_worlds` five times
`"adv_calculus"`; title "New in MathClass: World 15 — Advanced calculus"). Since cycle 30:
`2026-12-world-16` (`kind: "world"`, `date` `2026-12-11`, `world_key` `logic_matrices`,
`skill_keys` `["sets_venn", "logic_truth_tables", "matrix_operations",
"matrix_multiplication", "determinants_systems"]`, `skill_worlds` five times
`"logic_matrices"`; title "New in MathClass: World 16 — Logic, sets & matrices"). Later:
`2026-12-triangle-angles` (cycle 37), `2026-12-word-problems` (cycle 45) `2026-12-world-17` (`kind: "world"`, `date` `2026-12-23`, `world_key` `algebra_3`, its
seven skills; title "New in MathClass: World 17 — Algebra III") since cycle 48, `2026-12-world-18`
(`kind: "world"`, `date` `2026-12-23`, `world_key` `function_study`, its seven skills; title "New in
MathClass: World 18 — The study of functions") and, since cycle 49, the newest entry `2026-12-linear-programming`
(`kind: "skills"`, `date` `2026-12-23`, `world_key` `algebra_3`, its three skills; title "New in MathClass: Linear
programming"). A player who has not seen any notice
gets them all, newest first (one notice is shown at a time, the newest).

- `GET /api/content-updates/unseen` (auth) → `[ContentUpdate]` (bare array, newest first — later entries of the list are newer; since cycle 26): the
  updates released after the caller registered that the caller has not marked seen. Usually `[]`
  or one entry. The release time is when the server first ran with that entry (users created
  before it get the notice; a user created afterwards never sees it). There is no time limit on
  the notice (unlike `is_new`).
- `POST /api/content-updates/seen` (auth) `{"ids": ["2026-12-world-12"]}` → `{"marked": 1}`:
  marks those notices seen (they never come back). `ids`: array of at most 100 strings of at most
  64 characters (else 400 `validation_error`); unknown ids and ones already seen are ignored
  silently (`marked` counts only new rows). Idempotent. Seeing a notice does **not** clear
  `is_new` (opening does).
- `POST /api/content-updates/opened` (auth) `{"world_keys"?: ["statistics"], "skill_keys"?:
  ["read_charts"]}` → `{"marked": 2}`: reports that the player opened those worlds/skills (e.g.
  the world section was expanded or scrolled to by "Take me there"; opening a lesson or starting a
  session marks the skill by itself). Both fields optional (missing = `[]`), together at most 100
  strings (else 400 `validation_error`); keys that are not part of any content update, or unknown,
  are ignored silently. Idempotent.
Exported in `GET /api/me/export` (`content_updates`) and deleted with the account.
Testing note: a seeded user only gets the notice/`is_new` when its `users.created_at` is earlier
than the release time (`content_update_releases.released_at`).

## World exams (since cycle 11; skip-own-world rule since cycle 31)
A skip exam lets a player **skip a whole world**: passing the exam of world N unlocks every skill of
N (0 stars) and **opens world N+1 as if N had been completed**. It needs a
**perfect score**. Exams never give stars, XP, best times, streak days or leaderboard XP, and do not
count as practice sessions anywhere (stats, `sessions_played`, session badges, friends'
`last_active_date`).

Cycle 31 change (owner decision): until cycle 30 the exam of world N unlocked N only, was offered
while N was still locked, and world 1 had none. Now the exam skips **its own** world. The stored fact
(`world_unlocks` row, `unlocked_by_exam`, `passed`, `passed_at`, `exam_passed` badge) is the same, so
old passes keep working and simply also open the next world. The `ExamStatus` shape is unchanged.

Rules:
- **Every** world has an exam, world 1 included (`has_exam` is always `true`).
- It is **available** once the world is **reached** (any skill of the world is unlocked: by the
  previous world completed or skipped, by stars, or by grandfathering; world 1 is always reached) and
  while the world is **not completed** (not every non-extra skill has ≥2 stars, and the exam was not
  passed), there is no cooldown running for it and no exam is in progress. A world with all skills
  unlocked but fewer than 2 stars somewhere can still be skipped.
- An exam has **12 questions** that mix **all** skills of the world (every skill at least once; with
  6 skills that is 2 each, with 5 skills two of them get 3), in random order, made by the same
  generators, answer checker, tolerance and figures as practice, mostly at the harder levels of a
  session. No lessons, hints or explanations during the exam (`explanation` and `diagnosis` are
  `null` in answer responses; the review shows them after `finish`).
- **12/12 passes**: the world is **skipped** — every skill of it becomes unlocked and the next world
  opens (recorded server-side, permanent; never revoked), and the one-off badge `exam_passed` is
  awarded. Stars stay as they are. Anything less fails.
- After a **failed** (or expired) exam the same world has a **24 h cooldown**, counted from the end of
  that attempt (`finish` time, or `expires_at` for an expired one). Cooldowns are per world.
- An exam expires **30 minutes** after it starts (`expires_at`). Answers after that → 409
  `exam_expired`; it then counts as a failed attempt (with the answers given before `expires_at`).
  Expired exams are closed automatically the next time the user loads the curriculum, an exam
  status or starts an exam; `finish` on an expired, unclosed exam also closes it (200, `expired:
  true`).
- Only **one exam in progress** per user (any world).
- Admins can take exams like anyone (and, since cycle 31, appear on leaderboards like anyone).

`ExamStatus`:
```json
{"world_id": 2, "world_key": "addition_subtraction", "has_exam": true,
 "available": false, "reason": "cooldown",
 "passed": false, "passed_at": "RFC3339" | null,
 "retry_at": "RFC3339" | null,
 "active_exam": {"exam_id": "uuid", "world_key": "addition_subtraction",
                 "expires_at": "RFC3339"} | null,
 "total": 12, "time_limit_minutes": 30, "cooldown_hours": 24, "review": null}
```
- `review` (since cycle 58): `null` while the world is not finished; for a finished one (`reason`
  `passed` / `already_unlocked`): `"available"`, `"in_progress"` or `"other_exam_in_progress"`. See "Repeating an exam".
- `available` = `reason == null`. `reason` is the first that applies, in this order:
  `"passed"` (this exam was passed → the world is skipped), `"already_unlocked"` (since cycle 31:
  the world is **completed** — every non-extra skill has ≥2 stars — so there is nothing to skip),
  `"previous_world_locked"` (since cycle 31: the world is **not reached** yet — none of its skills is
  unlocked; the name is kept for compatibility), `"first_world"` (no longer returned since cycle 31),
  `"in_progress"` (an exam for **this** world is running: resume it with `GET
  /api/exams/{exam_id}/review`), `"other_exam_in_progress"` (an exam for another world is running;
  `active_exam.world_key` says which), `"cooldown"` (see `retry_at`).
- `retry_at`: end of the running cooldown for this world (the countdown target), `null` when none
  (show the countdown when `reason == "cooldown"`).
- `active_exam`: the user's running exam (any world), `null` when none.
- `passed_at`: when the exam was passed, `null` if never.

Endpoints (all auth; `CurrentUser` rules as usual):
- `GET /api/worlds/{world_key}/exam` → `ExamStatus`. Unknown key → 404 `not_found`.
- `POST /api/worlds/{world_key}/exam/start` (no body) → 200
```json
{"exam_id": "uuid", "world_id": 2, "world_key": "addition_subtraction", "total": 12,
 "started_at": "RFC3339", "expires_at": "RFC3339",
 "questions": [{"id": "uuid", "index": 0, "skill_id": 7, "kind": "numeric" | "choice",
   "input": "integer", "prompt": L10n, "expression": "47 + 38 = ?",
   "choices": ["10","12"] | null, "figure": Figure | null}]}
```
  Questions are like practice questions plus `skill_id` (which skill it tests). Errors, checked in
  this order: unknown world → 404 `not_found`; world not reached yet → 403
  `forbidden`; exam already passed or world already completed → 409 `exam_not_needed`; an exam
  already running (any world) → 409 `exam_in_progress` with extra fields `"exam_id"`,
  `"world_key"` and (since cycle 12) `"expires_at"` (RFC3339) of the running exam — show its
  remaining time; cooldown → 429 `exam_cooldown` with extra field
  `"retry_at": "RFC3339"`, e.g.
  `{"error": "exam_cooldown", "message": "you can retry this exam at …", "retry_at": "2026-12-07T10:15:00Z"}`.
- `POST /api/exams/{exam_id}/answer` `{question_id, answer, question_index?}` → same shape and validation as the
  practice answer:
  `{"correct": false, "correct_answer": null, "explanation": null, "diagnosis": null,
   "answered": 3, "correct_count": 2}` — `correct_answer`, `explanation` and `diagnosis` are
  **always `null`** here (since cycle 21 QA: the answers are only revealed by the review; `correct`
  still tells right from wrong).
  Unknown/other user's/malformed exam or question id → 404 `not_found`; finished exam → 400
  `validation_error`; question already answered → 400 `validation_error`; past `expires_at` → 409
  `exam_expired`.
- `POST /api/exams/{exam_id}/finish` (no body) →
```json
{"exam_id": "uuid", "world_id": 2, "world_key": "addition_subtraction",
 "correct_count": 12, "total": 12, "passed": true, "expired": false,
 "unlocked_skill_ids": [6, 7, 8, 9, 10], "retry_at": null,
 "new_badges": [Badge], "duration_ms": 312000}
```
  Unanswered questions count as wrong. `passed` = 12/12. `unlocked_skill_ids`: skills that became
  unlocked by this pass (curriculum order; since cycle 31 this includes the first skill of the next
  world when it was locked; `[]` on a fail). `retry_at`: end of the 24 h cooldown on a
  fail, `null` on a pass. `expired`: the exam was finished after `expires_at` (answers after it were
  refused). `duration_ms`: server clock, from start to finish (capped at the expiry time). There are
  **no** `stars`, `xp_gained`, `level`, `streak_days` or `new_record` fields. `new_badges`: usually
  `[]`; `[exam_passed]` on the first pass. Unknown/other user's exam → 404 `not_found`; already
  finished → 400 `validation_error`.
- `GET /api/exams/{exam_id}/review` (owner only, else 404) →
```json
{"exam_id": "uuid", "world_id": 2, "world_key": "addition_subtraction",
 "finished": true, "passed": false, "expired": false, "total": 12, "answered": 12,
 "correct_count": 11, "started_at": "RFC3339", "expires_at": "RFC3339",
 "questions": [ReviewQuestion + {"skill_id": 7}]}
```
  `ReviewQuestion` = the practice review question shape. `passed` is `null` while running. While the
  exam is running: answered questions show `your_answer`, `correct`, `correct_answer`; unanswered
  ones have `correct_answer: null`; `explanation` and `diagnosis` are `null` for **all** questions
  (no hints). After `finish` everything is shown, with diagnoses, like a finished practice session.
  Use it to resume a running exam (questions without `your_answer` are still open).

### Repeating an exam to review (since cycle 58)
- A **finished** world (completed with stars or skipped by its exam) can repeat its exam at any time:
  `POST /api/worlds/{key}/exam/start?review=true`. Same questions, 30 minutes, one exam at a time
  (409 `exam_in_progress`). World not finished → 400 `validation_error`. Without `?review=true` the
  answer is still 409 `exam_not_needed`.
- No cooldown, badge, unlock, stars or XP, whatever the score: `finish` has `retry_at: null`,
  `new_badges: []`, `unlocked_skill_ids: []`. The mistakes do show up in "My mistakes".
- `review: true` in the start, finish and review answers, and in the export's `exams`.

## Lessons (since cycle 7)
Every skill has a hand-written lesson (all five languages).

- `GET /api/skills/{skill_id}/lesson` (auth) → `Lesson`. Allowed for **unlocked** skills only:
  a locked skill → 403 `forbidden`; unknown or non-numeric id → 404 `not_found`.
  Counts as opening the skill (clears its `is_new`), except with `?prefetch=1` (or `true`; since
  cycle 41): same answer and access rules, but nothing is recorded. The app uses it to save lessons
  for offline use; any other value is a normal opening.
- `POST /api/skills/{skill_id}/lesson/seen` (auth, no body) → `{"skill_id": 5, "lesson_seen": true}`.
  Idempotent (calling it again keeps the first time). Same access rules as the GET (locked → 403,
  unknown → 404).

`Lesson`:
```json
{"skill_id": 8,
 "title": L10n,
 "intro": L10n,
 "steps": [L10n],
 "example": {"prompt": L10n,
             "expression": "47 + 38 = ?",
             "figure": Figure | null,
             "steps": [{"text": L10n, "expression": "7 + 8 = 15" | null}],
             "answer": "85"},
 "tips": [L10n],
 "common_mistakes": [L10n],
 "real_life": [{"text": L10n,
                "example": {"question": L10n, "answer": L10n} | null}],
 "real_life_icon": "cooking",
 "prev": LessonLink | null,
 "next": LessonLink | null,
 "related": [LessonLink]}
```
`LessonLink` (since cycle 17): `{"skill_id": 9, "title": L10n, "world_id": 2, "unlocked": true}`.
- `next` / `prev` = the skill right after / before this one in **curriculum order** (worlds by
  order, then skills by order; crossing world boundaries: the last skill of world 1 has `next` =
  the first skill of world 2). `next` is `null` at the last skill of the curriculum, `prev` is
  `null` at the first one. `title` = that skill's title (as in the curriculum), `world_id` = its
  world (differs from this lesson's world → the next world).
- `unlocked` follows the normal unlock rule for the caller, exactly as the curriculum's
  `unlocked`: stars (≥ 2 ★ on the previous skill / every skill of the previous world), worlds
  unlocked by a passed exam, and grandfathered (already practised) skills. A locked `next`
  is still returned (so the UI can show it disabled with "Get 2 ★ here…" when it is in the
  same world, or the exam hint when `world_id` differs); its lesson GET stays 403 until unlocked.
  `prev` can be locked too (e.g. the first skill of a world opened by exam).
- `related` (since cycle 37, always present, usually `[]`): other lessons worth opening from
  this one, shown as links (same `LessonLink` as `prev`/`next`, `unlocked` with the same rule; a
  locked one is shown disabled and its lesson GET stays 403). The World 10 `find_angle` lesson has
  `related: [triangle_angle_sum]` and a tip "The angles of a triangle add up to 180°, so in a
  right triangle the two acute angles add up to 90°: use that to check." (all 5 languages).
- `title` = the skill title (same as in the curriculum). `intro`: one or two short sentences.
- `steps`: the method, in order (2–5 items; the UI numbers them).
- `example`: one fully worked example. `prompt` is the question as it would be asked in practice
  (same wording style as session prompts). `expression` is `""` for the everyday word problems
  (since cycle 45: the prompt is a whole story, show the example without that line); otherwise it uses exactly the practice notation (see
  "Expression notation" below: fractions `3/4`, powers `2^3`, `√49`, U+2212 minus `−5`, `25%`,
  ratios `12:8`, `220 €`, shaded bars `■■□`, stars `★`). `steps` are meant to be revealed one by
  one; each has a `text` and an optional `expression` (a line of maths in the same notation, or
  `null`). `answer` is written like `correct_answer` (ASCII: `85`, `2/3`, `0.75`, `3:2`, `-5`, or a
  choice text such as `<` or `4 < √20 < 5`). `figure` (since cycle 10; always present): the
  example's drawing (see "Figures" below), `null` for skills without figures (worlds 1–7). Step
  expressions of world 7–8 lessons may use the algebra/geometry notation (`2x + 3 − 3 = 11 − 3`,
  `x = 4`, `P = 2 × (8 + 5) = 26`, `A = 3.14 × 4^2 = 50.24 ≈ 50.2`, `x = 180 − 130 = 50`).
  Worlds 9–11 (since cycle 13) use the notation of "Worlds 9–11 notation" below in examples and
  step expressions (`(x + 2)(x + 3) = x^2 + 5x + 6`, `f(3) = 2 × 3 + 1 = 7`,
  `sin θ = 3/5`, `x = 10 × sin 35° ≈ 5.7`, `f′(x) = 6x − 4`, `∫_0^2 (3x^2) dx = 2^3 − 0^3 = 8`).
  Figures in lessons (since cycle 13): world 10 examples (except `special_angles`: none) carry a `triangle` (with `angles`),
  `linear_functions` and `tangent_slope` examples a `graph`; the other world 9 and 11 lessons have
  `null`. Since cycle 24: the `read_charts` example has a `bar_chart`, the `pie_charts` example a
  `pie_chart`; the other world 12 lessons have `null`. World 12 examples use the "World 12
  notation" (data lists, emoji categories and counters, `P(…)`); step expressions are plain
  arithmetic (`4 + 8 + 6 + 5 + 7 = 30`, `30 ÷ 5 = 6`, `3/10 + 2/10 = 5/10 = 1/2`).
  Since cycle 26: the `time_clock` example has a `clock`, the `money_change` example a `coins`,
  the `transformations` example a `graph` (with the image `A′` drawn too, as a labelled point);
  `measurement_units` and `sequences` have `null`. Their examples and step expressions use
  "Cycle 26 skills notation" (`3.5 m = ? cm`, `3.5 × 100 = 350`, `3:40 + 20 min = 4:00`,
  `a(n) = 3n + 2`, `A(2, 3) → A′(2, −3)`).
  Since cycle 27 every world 13 example has a `graph`: `distance_midpoint` (the points A and B),
  `line_equations` (the points and the line through them as `poly`), `circles_plane` (the circle
  in `circles` with its centre `C`), `vectors_basic` and `vector_length_dot` (arrows in
  `vectors`). Examples and step expressions use the "World 13 notation"
  (`A(1, 2), B(4, 6) → AB = ?`, `AB = √(3^2 + 4^2) = √25 = 5`, `m = (8 − 2) ÷ (3 − 1) = 3`,
  `u + v = (3 + 2, −1 + 4) = (5, 3)`, `u · v = 2 × 4 + 3 × (−1) = 5`).
  Since cycle 28 (world 14) only the `growth_decay` example has a figure: a `graph` with the
  curve in `curves` and its start point; the other world 14 examples have `null`. Examples and
  step expressions use the "World 14 notation" (`2^3 × 2^4 = 2^?`, `2^3 × 2^4 = 2^(3 + 4) =
  2^7`, `log₂ 8 = 3 because 2^3 = 8` (as text), `4^x = 8 → 2^(2x) = 2^3 → 2x = 3 → x = 3/2`,
  `N(4) = 300 × 2^4 = 300 × 16 = 4800`, `S(10) = 10 × (3 + 39) ÷ 2 = 210`).
  Since cycle 29 (world 15) only the `area_under_curve` example has a figure: a `graph` with the
  curve in `poly` and the shaded region in `areas` (see "Figures"); the other world 15 examples
  have `null`. Examples and step expressions use the "World 15 notation"
  (`f′(x) = 2 × (x − 3) + (2x + 1) × 1`, `f′(2) = 2 × (−1) + 5 × 1 = 3`,
  `f′(x) = 4(3x + 1)^3 × 3`, `A′(x) = 60 − 4x = 0 → x = 15`,
  `∫_0^2 (x^2 − 4) dx = 8/3 − 8 = −16/3`, `y = 2x^3 + C`).
  Since cycle 30 (world 16) only the `sets_venn` example has a figure: a `venn` with counts and
  the asked region `"?"`; the other world 16 examples have `null`. Examples and step expressions
  use the "World 16 notation" (`n(A ∪ B) = n(A) + n(B) − n(A ∩ B) = 18 + 12 − 5 = 25`,
  `p = T, q = F: p ∧ ¬q = T ∧ T = T` (truth letters localized in prose only),
  `(A + B)₂₁ = 3 + (−2) = 1`, `(AB)₂₁ = 3 × 2 + (−1) × (−1) = 7`,
  `det(A) = 3 × 4 − 1 × 2 = 10`). Lesson step expressions with truth values use the canonical
  `T`/`F` (shown with the language's letters by the client, as in questions).
  Since cycle 46 (world 17) the `ruffini_division` example has a complete `ruffini` table; the other
  world 17 examples have `null`.
  Since cycle 48 (world 18) the examples of `asymptotes`, `growth_intervals`, `curvature_inflection`,
  `complete_graph` and `area_between_curves` have a `graph`; the other two have `null`.
  Since cycle 49 the three linear programming examples have a `graph` with `borders`.
- `tips`: 1–3 items. `common_mistakes`: 1–3 items. All L10n fields have five non-empty languages.
- `real_life` (since cycle 39, always present, every lesson): "In real life", 1 or 2 short,
  concrete situations where the topic is actually used. Each item:
  - `text`: L10n, 1–3 sentences (20–320 characters in every language).
  - `example`: a tiny worked "try it" or `null`. `question` (L10n, 10–240 characters) asks
    for one value; `answer` (L10n, 1–160 characters) is the full answer in words, e.g.
    `"450 g of flour"`, to be shown only after "Show answer" is pressed. Numbers in both
    follow the prose rule below (`es`/`eu`/`ca`/`gl` write `1,5`); they are plain text (no
    practice notation, no MathText needed, no `^`). Usually one item per lesson has an
    example.
  The section is shown after the explanation. Old clients ignore both fields; a client
  reading an old response (no `real_life`) just hides the card.
- `real_life_icon` (since cycle 39, always present): one key of a fixed set, for the card's
  icon. Keys and the suggested emoji: `shopping` 🛒, `cooking` 🍳, `sport` ⚽, `travel` 🧭,
  `time` ⏰, `building` 🏗️, `games` 🎲, `tech` 💻, `science` 🔬, `nature` 🌱, `music` 🎵,
  `health` 🩺, `jobs` 👷, `weather` 🌦️, `money` 💶, `space` 🚀. A client that meets an
  unknown key shows a generic icon (💡). No key is used by more than 13 lessons.
- Decimals in **prose** (every L10n text field: intro, steps, step `text`, tips, mistakes, prompt)
  follow the language (since cycle 14): `en` writes `35.5`, `es`/`eu`/`ca`/`gl` write `35,5` (lists
  of decimals there are separated by `;`). Every **expression** (`example.expression`, step
  `expression`) and `answer` keep the practice notation with `.` in all languages (the answer
  checker and MathText read it; answers may be typed with `.` or `,`).
- Symbolic powers in prose (lessons, explanations, diagnosis messages; since cycle 14) only use
  `x^n`, `x^(n − 1)` and `x^(n + 1)` (one-letter base not glued to a word, U+2212 minus inside the
  brackets; e.g. `a·x^n becomes n·a·x^(n − 1)`, `x^n → x^(n + 1) ÷ (n + 1)`): render the exponent
  as a superscript (brackets dropped). Since cycle 28 world 14 prose (lessons, explanations,
  diagnosis messages) also uses the powers of the "World 14 notation": a number or `a` raised to
  `x`, `t`, `n` or a bracketed exponent (`2^(3x)`, `2^(x + 1)`, `27^(1/3)`, `2^(−3)`,
  `(1/2)^t`), and logarithms `log₂ 8` — render them the same way as in expressions. Since
  cycle 29 world 15 prose also uses the "World 15 notation": `f′(x)`, `f″(x)`, `A′(x)`,
  `A″(x)`, `dy/dx`, `u′`, `v′`, `e^x`, `e^(3x)`, `e^(−2x)`, roots `√(2x + 1)`, `u^(1/2)`,
  integrals `∫_0^2 (x^2 − 4) dx`, bracketed powers `(3x + 1)^3` and the product dot `u′·v`
  (as `a·x^n` in world 11 prose) — render them the same way as in expressions.

## Worksheets (since cycle 38)
A printable worksheet for one skill: a deterministic set of questions (with answers) to solve
on paper. The client renders it as a print view (`/worksheet/:skillId?count=&seed=`).

- `GET /api/skills/{skill_id}/worksheet?count=10|20&seed=<code>` (auth) → `Worksheet`.
  - **Access**: any logged-in user for a skill that is **unlocked** for them (the same rule as
    the lesson and practice); a **teacher** (`is_teacher: true`) for **any** skill, locked or
    not. A locked skill for a non-teacher → 403 `forbidden`; unknown or non-numeric id → 404
    `not_found`. 401 `unauthorized` without a session, 403 `password_change_required` as usual.
  - `count`: `10` or `20` (absent or empty → `10`); anything else → 400 `validation_error`
    (`"count must be 10 or 20"`).
  - `seed`: the sheet's code, trimmed and uppercased, then 1–16 characters `A–Z` / `0–9`
    (e.g. `K7P2QX`); anything else → 400 `validation_error` (`"seed must be 1 to 16 letters or
    digits"`). Absent or empty → the server picks a new random seed (6 characters from the
    join-code alphabet `ABCDEFGHJKMNPQRSTUVWXYZ23456789`) and returns it in `seed`: the "New
    questions" button simply calls without `seed` (or with a code it makes up) and puts the
    returned `seed` in the URL.
  - **Deterministic**: the same skill + `seed` + `count` always gives exactly the same sheet
    (same questions, order, choices, figures and answers), for every user — so a teacher can
    reprint it or share the code with a class. A different `count` gives a different sheet (not
    a prefix). Reproducibility holds within one release (a generator change in a later cycle
    may change the sheet of an old code).
  - **Rate limit**: `RATE_LIMIT_WORKSHEETS` (default 60 per 600 s per user, **every** call
    counts, checked right after authentication, before the query is looked at) → 429
    `rate_limited`.
  - **No side effects**: it is a pure read. It never creates a session or stores questions, and
    never changes progress, stars, best scores/times, XP, level, the streak (or shields), weekly
    goals, mistakes, badges, `is_new` / content-update state, lesson-seen state, or any
    anti-farming / session-rule counters. Answers to a worksheet are never sent to the server.
  - Questions use the existing generators with a spread of difficulty (question `i` of `count`
    uses the practice difficulty position `i` of a `count`-question session: easiest first),
    and the session rules (no repeated question, no two consecutive equal answers).

`Worksheet`:
```json
{"skill_id": 8, "skill_key": "add_within_100", "title": L10n,
 "world": {"id": 2, "key": "add_sub", "title": L10n},
 "seed": "K7P2QX", "count": 10,
 "instructions": L10n,
 "questions": [WorksheetQuestion]}
```
`title` = the skill title, `world.title` = its world's title (as in the curriculum).
`instructions` = a short fixed text for the top of page 1 ("Answer every question in the space
given. Show your working.", all 5 languages). `questions` has exactly `count` items.

`WorksheetQuestion` — every question is answerable with a pen (the **paper form** of a practice
question). All keys are always present (`null` when not used):
```json
{"number": 1,
 "format": "write" | "choice" | "match" | "order" | "number_line" | "matrix",
 "input": "integer" | "decimal" | "fraction" | "ratio" | "time" | "point" | "matrix" | "choice" | "match" | "order" | "number_line",
 "prompt": L10n,
 "instruction": L10n | null,
 "expression": "47 + 38 = ?",
 "figure": Figure | null,
 "choices": [{"letter": "A", "text": "12", "label": L10n | null}] | null,
 "match": {"left": ["7 × 8", "6 × 9", "4 × 7"],
           "right": [{"letter": "A", "text": "54"}, {"letter": "B", "text": "28"}, {"letter": "C", "text": "56"}]} | null,
 "order": {"items": [{"letter": "A", "text": "3/4"}, {"letter": "B", "text": "1/2"}], "direction": "asc" | "desc"} | null,
 "number_line": {"min": "0", "max": "1", "step": "1/4", "labels": ["0", "1/2", "1"]} | null,
 "matrix": {"rows": 2, "cols": 2} | null,
 "answer": {"text": "85",
            "letter": "B" | null,
            "label": L10n | null,
            "letters": ["C", "A", "B"] | null},
 "working": L10n | null}
```
- `number`: 1-based position on the sheet. `prompt`, `expression`, `figure` and `input` are
  exactly what the practice question would show (same notation, MathText, decimals localized in
  `prompt` prose only; `figure` is the same `Figure` object as in practice — see "Figures" —
  and the client draws it as SVG, black on white for print). `input` tells the client what
  answer space to draw (e.g. `__ : __` for `time`, `( __ , __ )` for `point`, a line for the
  others).
- `instruction`: a fixed paper instruction for the format (5 languages), shown under the
  prompt; `null` for `write`, except a written answer that must be in lowest terms whose prompt
  does not already say so → "Give the answer in its simplest form." (cycle 38 QA):
  - `choice` → "Circle the letter of the right answer.";
  - `match` → "Write the letter of its partner next to each number.";
  - `order` → "Write the letters in the right order.";
  - `number_line` → "Mark the answer on the number line with an arrow.";
  - `matrix` → "Write a number in every box of the matrix.".
- **Formats** (the paper form of each practice kind):
  - `write` (practice `kind: "numeric"`, every `input` except `matrix`): write the answer.
  - `choice` (practice `kind: "choice"`): `choices` lists the options in order with letters
    `A`, `B`, `C`, …; `text` is the raw choice (practice notation) and `label` its localized
    label when the practice question has `choice_labels` (show the label, e.g. "True (T)" /
    "Inside the circle", instead of the raw text), else `null`.
  - `match` (interactive match): `left` items are numbered 1, 2, … by the client (in order);
    `right` items carry letters. The pupil writes a letter next to each number.
  - `order` (interactive order): the items carry letters; the pupil writes the letters in the
    asked order (`direction` `asc` = smallest / shortest / cheapest / least likely first, as the
    prompt says; `desc` the other way).
  - `number_line` (interactive number line): the client draws the line (ticks at every
    `min + k·step`, the `labels` printed, as in practice); the pupil marks the value with an
    arrow.
  - `matrix` (practice `input: "matrix"`): the client draws an empty `rows` × `cols` grid.
- `answer` (for the answer key; print it on a separate last page):
  - `text`: always present, the correct answer as a printable string. `write` / `number_line` /
    `matrix`: the practice `correct_answer` (ASCII `-5`, `2/3`, `3:2`, `3:05`, `(3, -2)`,
    `[[1, -2], [3/5, 4]]`; render with MathText). `choice`: the raw correct choice. `match`:
    `"1 → C, 2 → A, 3 → B"`. `order`: the items in the asked order joined by `" < "` (`asc`) or
    `" > "` (`desc`), e.g. `"1/3 < 1/2 < 3/4"`.
  - `letter`: `choice` only — the letter of the correct option. `label`: `choice` only — its
    localized label when the options have labels.
  - `letters`: `match` — for each left item in order, the letter of its partner
    (`["C", "A", "B"]` = 1 → C, 2 → A, 3 → B); `order` — the letters in the asked order.
- `working`: the generator's short explanation (the same text practice shows after an answer),
  when it has one; `null` otherwise. Show it in the answer key under the answer.

## Practice sessions
- `POST /api/skills/{skill_id}/sessions` (auth, skill must be unlocked else 403 `forbidden`) →
```json
{"session_id": "uuid", "skill_id": 1, "total": 10,
 "questions": [{"id": "uuid", "index": 0,
   "kind": "numeric" | "choice" | "match" | "order" | "number_line",
   "input": "integer" | "decimal" | "fraction" | "ratio" | "time" | "point" | "matrix" | "choice" | "match" | "order" | "number_line",
   "prompt": L10n, "expression": "7 + 5 = ?", "choices": ["10","12","13"] | null,
   "figure": Figure | null,
   "match": Match, "order": Order, "number_line": NumberLine,
   "matrix": {"rows": 2, "cols": 2}}]}
```
  `matrix` (since cycle 30) is present only on questions with `input: "matrix"` (absent
  otherwise): the size of the matrix to type (`rows`, `cols` each 1–3; see "Matrix answers"
  below). Those questions have `kind: "numeric"` and `choices: null`.
  `match` / `order` / `number_line` (since cycle 21) are present only on questions of that
  `kind` (absent otherwise; see "Interactive questions" below). This is the **practice question
  shape**, used everywhere a question is sent (practice, mistakes, exams, duels, daily challenge,
  reviews).
  The server generates the questions (random, difficulty by skill) and keeps the answers.
  **Session rules (since cycle 17)**, for every session kind (practice, mistakes, exam, duel,
  daily): no question appears twice in one session (same English prompt + expression + figure)
  and no two consecutive questions have the same correct answer (compared as answers are
  checked, so `1/2` and `0.5` are the same). A candidate breaking a rule is regenerated (bounded:
  80 tries at the planned difficulty, then 20 at each other difficulty position, nearest first,
  so a skill with a tiny pool, e.g. `special_angles` with 6 easy questions, may drift one level
  rather than repeat). Skills where the rules are mathematically impossible: **none** (every
  skill has ≥ 13 distinct questions and ≥ 3 distinct answers over all levels; tests check 200+
  sessions per skill and kind).
  Since cycle 45 a session also avoids telling the same everyday word problem again with other
  numbers while its difficulty level has another one (10 questions: 10 different situations); this
  never breaks a rule nor changes the difficulty.
  `input` (optional for clients; always sent since cycle 4) tells the UI which keys to offer:
  `integer` (digits, and `-` in worlds 6–7 where answers can be negative), `decimal` (digits + `.`/`,`),
  `fraction` (digits + `/`; in world 7 also `-`, answers can be negative fractions), `ratio`
  (digits + `:`), `time` (since cycle 26: digits + `:`, a clock time `h:mm`), `point` (since
  cycle 26: digits, `-`, `(`, `,`, `)`, coordinates `(x, y)`), `choice` (= `kind: "choice"`).
  `time` and `point` questions have `kind: "numeric"` (typed). Worlds 7–8 never need letters on the keypad:
  every typed answer is a number (integer, fraction or decimal). Where typed answers can be
  negative: world 6, and world 7 skills `evaluate_expressions`, `simplify_like_terms`,
  `equations_negatives_fractions`. Decimal answers: world 8 `area_circle_circumference` and
  `pythagoras` (rounded cases), sent with `input: "decimal"`.
  Worlds 9–11 (since cycle 13) never need letters either. **Every typed answer in worlds 9–11 may
  be negative** (offer `-` for `integer`, `fraction` and `decimal`), except the world 10 rounded
  answers (`find_side`, `find_angle`, `sine_cosine_rule`: lengths and angles, always positive,
  but accepting `-` is harmless). Per skill: `expand_factorise`, `function_values`,
  `simultaneous_equations`, `derivative_power_rule`, `tangent_slope`, `stationary_points` →
  `integer`; `quadratic_equations`, `linear_functions`, `trig_ratios_right_triangle`,
  `limits_basic`, `integral_basic` → `fraction` (digits, `/`, `-`; whole numbers and decimals
  are accepted too, compared by value); `find_side`, `find_angle`, `sine_cosine_rule` → `decimal`
  (digits, `.`/`,`, `-`); `special_angles` → `choice` or `integer` (a typed angle in degrees).
  Any skill may also send `choice` questions.
  Cycle 26 skills (see "Cycle 26 skills notation" below): `money_change` → `decimal` (euros) or
  `integer` (a number of coins); `time_clock` → `time` or `integer` (a duration in minutes);
  `measurement_units` → `decimal`; `sequences` → `integer` (may be negative: offer `-`);
  `transformations` → `point` (coordinates may be negative). All five also send `choice`.
  `triangle_angle_sum` (since cycle 37) → `integer` (degrees, or x), plus `choice` (numbers, or
  the true/false keys `T`/`F`).
  Everyday word problems (since cycle 45, see "Everyday word problems" below) → `integer`;
  `problems_fractions` also `fraction` (any equal value is right, lowest terms not required);
  `problems_geometry` also `decimal`; all of them `choice` (calculations or equations).
  World 12 (since cycle 24): `mean_median_mode` → `decimal` (mean, median: digits, `.`/`,`; the
  median of an even count may end in `.5`, a mean has at most 1 decimal place) or `integer` (mode,
  a missing value); `range_spread`, `read_charts` → `integer` (`range_spread` lists may contain
  negative numbers and a missing smallest value may be negative: offer `-`); `pie_charts` →
  `fraction` (a fraction **in lowest terms**: `/`) or `integer` (a count or a percentage);
  `probability_basic`, `combined_events` → `fraction` (in lowest terms, the default), `decimal`
  (when the prompt says "as a decimal") or `integer` (a percentage, `… = ?%`, or a number of
  outcomes). No world 12 answer is negative except those `range_spread` values.
  World 13 (since cycle 27, see "World 13 notation"): `distance_midpoint` → `integer` (an exact
  length), `decimal` (a length rounded to 1 decimal place, the prompt says so) or `point` (a
  midpoint or a missing endpoint); `line_equations` → `fraction` (a slope: whole number or
  fraction, may be negative; `-`, `/`) or `integer` (an intercept `b`, may be negative);
  `circles_plane` → `point` (the centre) or `integer` (a radius); `vectors_basic` → `point` (a
  vector `(x, y)`, written like a point); `vector_length_dot` → `integer` (a length, a dot
  product or the value of `k`; dot products and `k` may be negative) or `decimal` (a length
  rounded to 1 decimal place). Every world 13 skill also sends `choice` questions.
  World 14 (since cycle 28, see "World 14 notation"): `powers_exponent_rules` → `integer` (a
  missing exponent `… = 2^?`, may be negative) or `fraction` (a value: whole number or fraction,
  e.g. `1/8`, `9/4`); `log_basics` → `fraction` (a logarithm: whole, negative or a fraction such
  as `1/2`, `5/3`) or `integer` (a missing argument `… = log₂ ?`); `exponential_equations` →
  `fraction` (x: whole, negative or a fraction such as `3/2`, `-3/2`, `1/9`); `growth_decay` →
  `integer` (an exact amount, a number of periods `t`, or a percentage `?%`) or `decimal` (an
  amount rounded to 1 decimal place, the prompt says so; tolerance 0.05); `series_sums` →
  `integer` (a finite sum, may be negative) or `fraction` (a sum to infinity such as `27/4`). All
  `fraction` answers are compared by value (lowest terms **not** required; `3/2` = `6/4` = `1.5`);
  offer `-` and `/` for every world 14 skill. Every world 14 skill also sends `choice` questions.
  World 15 (since cycle 29, see "World 15 notation"): `product_quotient_rule` and `chain_rule`
  → `fraction` (a value of the derivative f′(a): whole, negative or a fraction such as `-7/4`,
  `1/3`); `optimisation` → `integer` (the x of the optimum, or the optimal value; never
  negative); `area_under_curve` → `fraction` (an area: whole or a fraction such as `23/3`,
  never negative); `differential_equations_intro` → `fraction` (a value y(b): whole, negative or
  a fraction). Fractions compared by value (lowest terms not required). Offer `-` and `/` for
  every world 15 skill. Every world 15 skill also sends `choice` questions (numbers, or
  expressions compared as text: derivatives, functions `y = …`).
  World 16 (since cycle 30, see "World 16 notation"): `sets_venn` → `integer` (a count, never
  negative) or `choice` (sets, set expressions); `logic_truth_tables` → `choice` (`T`/`F` with
  `choice_labels`, or statements) or `integer` (a number of rows); `matrix_operations` and
  `matrix_multiplication` → `matrix` (a whole matrix; entries may be negative) or `integer` (one
  entry, may be negative); `matrix_multiplication` sizes are `choice`; `determinants_systems` →
  `integer` (a determinant or k, may be negative), `fraction` (an entry of an inverse or a
  solution x, y: whole, negative or a fraction such as `-7/10`) or `matrix` (a whole inverse with
  fraction entries). Offer `-` for every typed world 16 answer and `/` for `fraction` and
  `matrix`. Every world 16 skill also sends `choice` questions.
  **Matrix answers (since cycle 30)**, `input: "matrix"`: show a grid of `rows` × `cols` small
  inputs (keyboard and screen-reader friendly: each cell labelled "row 1, column 2"; digits, `-`
  and `/` in every cell) and send the **canonical string** `[[a, b], [c, d]]`: rows in order,
  each row in brackets, cells separated by `, ` and rows by `, ` inside an outer pair of
  brackets, ASCII `-` for negatives, fractions `a/b`; e.g. `"[[1, -2], [3/5, 4]]"` (2 × 2) or
  `"[[1, 2, 3], [4, 5, 6]]"` (2 × 3). The server is lenient: spaces anywhere, `−` (U+2212) for
  minus, the outer brackets optional, rows also separated by `;` (`1, -2; 3/5, 4`) and cells
  also by spaces when a row has no comma (`1 -2; 3 4`), a single row of `rows × cols` cells is
  read row by row; each cell is a whole number, a fraction `a/b` or a decimal with `.` (`,` is
  always a separator, never a decimal comma). Cells are compared **by value** (`2/4` = `1/2` =
  `0.5`, lowest terms not required). Wrong size, an empty cell or a cell that is not a number →
  400 `validation_error` ("answer must be a 2 × 2 matrix like [[1, 2], [3, 4]]"; the question
  is not consumed). `correct_answer` is the canonical string (ASCII minus, fractions in lowest
  terms), e.g. `"[[3/5, -7/10], [-1/5, 2/5]]"`.
  **Zero denominator**: a cell written as a fraction with denominator 0 (`1/0`, `3/0.0`, anywhere
  in the answer) is a 400 `validation_error` with the specific message `"a matrix cell has a zero
  denominator: a fraction cannot have 0 at the bottom"` (instead of the generic size message; the
  question is not consumed). The message is English only, like the other validation errors; the
  client should reject `/0` itself before sending and show its own localized text.
  **Choice labels (since cycle 24)**: a `choice` question may carry `"choice_labels": [L10n, …]`
  (same length and order as `choices`): show the label in the user's language instead of the raw
  choice string, but still **send the raw choice string** as the answer (it is also what
  `correct_answer` / `your_answer` contain; map it back with the labels for display). Absent on all
  other questions. Used by the likelihood choices of `probability_basic`: the choices are the keys
  `impossible`, `unlikely`, `even_chance`, `likely`, `certain` (always all five, in this order,
  from 0 to 1), labelled e.g. "Impossible" / "Imposible" / "Ezinezkoa" / "Impossible" / "Imposible".
  Their meaning: probability 0, between 0 and 1/2, exactly 1/2, between 1/2 and 1, exactly 1.
  `choice_labels` is sent everywhere questions are sent (practice, mistakes, exams, duels, daily,
  reviews). Since cycle 27 also used by the "inside, on or outside the circle?" questions of
  `circles_plane`: the choices are the keys `inside`, `on`, `outside` (always all three, in this
  order), labelled e.g. "Inside the circle" / "Dentro de la circunferencia" / "Zirkunferentziaren
  barruan" / "Dins de la circumferència" / "Dentro da circunferencia", "On the circle" …,
  "Outside the circle" ….
  Since cycle 30: `logic_truth_tables` true/false choices are the keys `T`, `F` (always both,
  in this order) labelled "True (T)" / "Verdadero (V)" / "Egia (E)" / "Vertader (V)" /
  "Verdadeiro (V)" and "False (F)" / "Falso (F)" / "Faltsua (F)" / "Fals (F)" / "Falso (F)"; and
  the `matrix_multiplication` size choices may mix plain sizes (`2 × 4`) with the key
  `not_defined`: then `choice_labels` has an entry for **every** choice — the plain ones carry
  their own text in all five languages, `not_defined` is labelled "Not defined" / "No está
  definido" / "Ez dago definituta" / "No està definit" / "Non está definido".
  `figure` (since cycle 10; always present): a drawing to show with the question (see "Figures"
  below), `null` for questions without one (all of worlds 1–7; every world 8 question has one,
  except the true/false questions of `triangle_angle_sum` (cycle 37), which have `null`;
  since cycle 13: every world 10 question except `special_angles` has a `triangle`; some
  `linear_functions` questions and every `tangent_slope` question have a `graph`; all other
  world 9 and 11 questions have `null`; since cycle 24: every `read_charts` question has a
  `bar_chart` or a `table`, every `pie_charts` question a `pie_chart`, and `probability_basic`
  spinner questions a `pie_chart` with `spinner: true`; the other world 12 questions have
  `null`; since cycle 26: `time_clock` clock-reading and "the clock shows the time now" questions
  have a `clock`, `money_change` "how much money is there?" questions a `coins`, and every typed
  or choice `transformations` question a `graph` (grid, the point or triangle, and the mirror line
  if any); the other questions of these skills have `null`; since cycle 27, world 13: every
  typed or choice question of `distance_midpoint` and every `line_equations` question with two
  points has a `graph` with the given points; `circles_plane` "which equation" questions a
  `graph` with the circle (`circles`) and its centre `C`, and "radius from the centre and a point"
  questions a `graph` with `C` and `P`; `vectors_basic` and `vector_length_dot` questions a `graph`
  with the given vectors as arrows (`vectors`) or the given points; the other world 13 questions
  (equations to read, parallel/perpendicular slopes, inside/on/outside) have `null`; since
  cycle 28, world 14: the exact-value `growth_decay` questions `N(t) = … → N(4) = ?` (not the
  rounded ones, not `?%`, not `t = ?`) have a `graph` with the curve in `curves` (see "Figures");
  every other world 14 question has `null`; since cycle 29, world 15: every typed or choice
  `area_under_curve` question has a `graph` with the curve(s) and the shaded region(s) in
  `areas` (see "Figures"); `optimisation` fence questions have a `rect` and box questions a
  `cuboid` with symbolic labels (`"x"`, `"60 − 2x"`; since cycle 30 the "against a wall" fence
  `rect` has `wall: "top"`); every other world 15 question has `null`; since cycle 30, world 16:
  `sets_venn` Venn-region questions have a `venn` with counts and the asked region `"?"`, and
  shaded-region questions a `venn` with `shaded` and no counts; every other world 16 question
  (set lists, counting problems, logic, matrices) has `null`; since cycle 46, world 17:
  `ruffini_division` "which number goes in place of “?”" questions have a `ruffini` table, the others
  `null`; since cycle 48, world 18: the questions that are read from a drawing (see its notation) have a
  `graph` or a `graphs`, integral and area questions a `graph` with the shaded region, the others `null`; since cycle 49 the linear
  programming questions read from a drawing have a `graph` with `borders`, or a `graphs`, the others `null`).
  Expression notation: fractions `3/4`, powers `2^3`, square roots `√49`, ratios `12:8`, negative
  numbers with U+2212 `−5` (second operands in brackets: `4 × (−2)`), shaded bars `■■■□□`,
  decimals with `.` (e.g. `0.75`), percentages `25%`, euro amounts `220 €` (e.g. `220 € + 25% = ?`,
  `80 € → 60 €`). Choices may contain the same notation (`3/8`, `−5`,
  `4 < √20 < 5`).
  Algebra (world 7, since cycle 10): the unknown is always `x`; a number before `x` multiplies it
  (`2x` = 2 × x, `−x`), `x^2`, brackets multiply (`3(x + 2)`), `x/4` = x ÷ 4. Shapes:
  - evaluate: `x = 3 → 2x + 5 = ?` (the value of `x` first, then the expression);
  - like terms: `3x + 5x = ?x` (answer: the coefficient, `8`), `4x + 3 − 6x = ?x + 3` (answer
    `-2`), `5x + 3 + 2x − 7 = 7x + ?` (answer: the number term, `-4`); choice questions show the
    expression alone (`3x + 2x − 4`) and choices are expressions (`5x − 4`, `5x + 4`, `x − 4`, …,
    compared as text);
  - equations: the equation itself, no `?` (`x + 7 = 12`, `3x = 21`, `x/4 = 5`, `2x + 3 = 11`,
    `3(x − 2) = 12`, `5x + 2 = 2x − 7`); the answer is the value of `x`.
  Geometry (world 8, since cycle 10): the expression names what is asked, the numbers are in the
  `figure` (units in the prompt and labels): `P = ?` (perimeter), `A = ?` (area), `C = ?`
  (circumference), `V = ?` (volume), `x = ?` (the side or angle labelled `x` in the figure). When
  a total is given it comes first: `P = 36 cm, x = ?`, `A = 48 cm², x = ?`, `V = 120 cm³, x = ?`.
  Choices of "in terms of π" questions look like `16π`, `8π` (compared as text); a coefficient of
  1 is not written (`π`, never `1π`; since cycle 11). Units: `cm`,
  `m`, `cm²`, `m²`, `cm³`, `m³`; angles in degrees `130°`; `π`; `≈` (approximately).
  **Worlds 9–11 notation** (since cycle 13). Everything of world 7 still applies (`2x`, `x^2`,
  `3(x + 2)`, U+2212 minus, ` → ` separates what is given from what is asked, `?` = the number
  to type). New: `(x + 3)(x − 5)` (brackets side by side multiply), `(x + 4)^2`, `x^3`, the
  letters `y` (second unknown), `m` (slope), `b` (y-intercept), function names `f`, `g` with
  `f(x) = …` definitions and calls `f(4)`, `f(g(2))`, the derivative prime **U+2032** `f′(x)`,
  `f′(2)` (never an ASCII apostrophe), `θ` (an angle), `sin`, `cos`, `tan` followed by a space
  and the angle (`sin θ`, `cos 60°`, `tan x`), `√3/2` (= (√3)/2, the root covers only the
  number right after it), `lim x→3`, `∫_a^b (…) dx`, sets `{−5, 3}`. Shapes, skill by skill:
  - `expand_factorise`: an identity with one `?`; the answer is the whole number that makes it
    true, **including its sign**: `(x + 3)(x + 4) = x^2 + ?x + 12` (`7`), `(x + 3)(x − 5) = x^2 −
    2x + ?` (`-15`), `(x + 3)(x − 5) = x^2 + ?x − 15` (`-2`), `(2x + 1)(x − 3) = 2x^2 + ?x − 3`
    (`-5`), `(x + 4)^2 = x^2 + ?x + 16` (`8`), `x^2 + 7x + 12 = (x + 3)(x + ?)` (`4`), `x^2 − x −
    12 = (x + 3)(x + ?)` (`-4`), `x^2 − 49 = (x + 7)(x − ?)` (`7`), `6x + 15 = ?(2x + 5)` (the
    common factor, `3`). Choice questions show the quadratic alone (`x^2 + 5x + 6`) and the
    choices are factorised forms (`(x + 2)(x + 3)`, `(x − 2)(x − 3)`, `(x + 1)(x + 6)`, …,
    compared as text).
  - `quadratic_equations`: the equation, no `?` (`x^2 − 5x + 6 = 0`, `x^2 = 49`, `(x − 3)(x + 5)
    = 0`, `x^2 + 6x = 16`, `2x^2 − 3x − 2 = 0`). Every equation has two different rational
    solutions; the prompt says which one to type: the **larger** or the **smaller** solution
    (integers, or a fraction such as `-1/2` in the hardest questions). Choice questions ask for
    both: choices are sets `{2, 3}`, `{−3, 5}`, `{−1/2, 2}` (smaller first, compared as text).
  - `linear_functions`: the line is `y = mx + b`; asked `m = ?` (slope) or `b = ?` (y-intercept).
    From two points: `(1, 3), (3, 7) → m = ?`, `(−2, 5), (2, −3) → b = ?`. From a graph: the
    expression is just `m = ?` or `b = ?` and the `graph` figure shows the line with two marked
    points (their coordinates are in the point labels). Slopes may be fractions (`2/3`, `-1/2`)
    and negative; intercepts are whole numbers (may be negative).
  - `function_values`: definitions, then the call: `f(x) = 3x − 2 → f(4) = ?`,
    `f(x) = x^2 − 3x → f(−2) = ?`, composition `f(x) = 2x + 1, g(x) = x^2 − 3 → f(g(2)) = ?`
    (definitions separated by `, `). Whole-number answers, may be negative.
  - `simultaneous_equations`: two equations in `x` and `y` separated by `, `, then the unknown
    asked: `x + y = 10, x − y = 4 → x = ?` or `… → y = ?`. Whole-number solutions, may be
    negative.
  - `trig_ratios_right_triangle`: `sin θ = ?`, `cos θ = ?`, `tan θ = ?`; the right triangle and
    its side lengths are in the figure, `θ` marks the angle (`angles` label). Answer a fraction
    (`3/5`; equivalent values like `6/10` or `0.6` are accepted).
  - `find_side`: `x = ?`; the figure is a right triangle with one acute angle given (`35°`), one
    side given and the side `x` to find. The prompt says "round to 1 decimal place".
  - `find_angle`: `x = ?`; the right triangle has two sides given and the angle labelled `x` (in
    degrees, rounded to 1 decimal place).
  - `special_angles`: exact values at 30°, 45°, 60° (and 0°/90° for sin and cos in the hardest
    questions): `sin 60° = ?` with choices `√3/2`, `1/2`, `√2/2`, `√3` (compared as text; values
    used: `0`, `1/2`, `√2/2`, `√3/2`, `1`, `√3/3`, `√3`); or the other way round, typed in
    degrees (`input: "integer"`): `cos x = 1/2 → x = ?` (`60`; x is always an angle between 0°
    and 90°).
  - `sine_cosine_rule`: `x = ?`; the figure is a triangle without a right angle; sides and angles
    are labelled (`angles`), the unknown side or angle is labelled `x`; rounded to 1 decimal place
    (lengths in cm, angles in degrees).
  - `limits_basic`: `lim x→3 (x^2 − 9)/(x − 3) = ?` (a removable 0/0: factorise and cancel; `6`),
    `lim x→2 (x^2 + 3x − 1) = ?` (plain substitution), `lim x→−1 (x^2 − 1)/(x^2 + x) = ?`. The
    numerator and the denominator are always in brackets; answers are integers or fractions.
  - `derivative_power_rule`: `f(x) = 4x^3 → f′(x) = ?x^2` (the coefficient, `12`),
    `f(x) = 4x^3 → f′(x) = 12x^?` (the exponent, `2`), `f(x) = x^3 − 2x^2 + 5 → f′(2) = ?` (the
    derivative's value, `4`).
  - `tangent_slope`: `f(x) = x^2 − 4x + 3, x = 3 → m = ?` (the slope of the tangent at x = 3)
    or `… → b = ?` (the y-intercept of that tangent line y = mx + b); the `graph` figure shows the
    curve, the point and the tangent. Whole-number answers.
  - `stationary_points`: `f(x) = x^2 − 6x + 5 → x = ?`; the prompt says whether the **minimum**
    or the **maximum** is asked (the x-coordinate of that stationary point; cubics such as
    `f(x) = 2x^3 − 9x^2 + 12x` have one of each). Whole-number answers.
  - `integral_basic`: `∫_0^2 (3x^2 + 1) dx = ?` — `∫_a^b` = definite integral from the lower
    limit `a` (after `_`) to the upper limit `b` (after `^`), both whole numbers (U+2212 for
    negatives: `∫_−1^2`); the integrand is always in brackets, followed by ` dx`. Answers are
    integers or fractions (`26/3`).
  Units in world 10: lengths `cm` (in labels), angles `°`.
  **World 12 notation** (since cycle 24, "Statistics & probability"). Data lists are numbers
  separated by `, ` (U+2212 minus for negatives). Categories of charts and counters in bags are
  single emoji (language-neutral, no variation selector), each a different shape: chart
  categories such as `🍎`, `🍌`, `🍇`, `🍓`, `🍊`, `🍐`, `🐱`, `🐶`, `🐰`, `🐟`, `🐦`, `🚲`, `🚌`,
  `🚗`, `🚶`; counters `🔴` (red circle), `🟦` (blue square), `⭐` (yellow star), `💚` (green
  heart), `🔶` (orange diamond). Experiments: `🎲` = a fair six-sided die (1–6), `🪙` = a fair coin
  (heads or tails). `P(…)` = probability, ` → ` separates what is given from what is asked, `n` =
  a number of things (people asked, possible outcomes). Shapes, skill by skill:
  - `mean_median_mode`: the data list, e.g. `4, 8, 6, 5, 7` (5–9 values, not sorted); the prompt
    asks for the **mean** (`Find the mean of the data.`), the **median** (`Find the median of the
    data.`) or the **mode** (`Find the mode of the data.`; the data always has exactly one mode).
    Mean: exact, a whole number or 1 decimal place; median of an even count: the mean of the two
    middle values (may end in `.5`). Hardest level also: a list with one `?`, e.g.
    `3, 8, ?, 5, 9`, and the prompt `The mean of these numbers is 6. What is the missing number?`
    (whole-number answer).
  - `range_spread`: the data list; `Find the range of the data.` (largest − smallest; lists may
    contain negative temperatures such as `−3`). Or a list with one `?` and the prompt `The range
    of the data is 10 and the missing number is the largest. What is the missing number?` (or
    `… is the smallest. …`). Hardest level also a choice: `A: 4, 6, 7, 9; B: 1, 5, 8, 12; C: 5, 6,
    6, 8` (three sets, ranges all different) with `Which set of data is the most spread out
    (largest range)?` (or `least spread out (smallest range)`); choices `A`, `B`, `C`.
  - `read_charts`: the figure (`bar_chart`, pictogram = `bar_chart` with `glyph`, or `table`)
    gives a value per category; the expression is the sum to work out with the categories'
    values: `🍎 = ?` (the value of a category), `🍎 − 🍌 = ?` (how many more), `🍎 + 🍌 = ?`,
    `🍎 + 🍌 + 🍇 + 🍓 = ?` (a total). The prompt gives the context ("The bar chart shows the
    favourite fruit of a class. How many pupils chose 🍎?"). Whole-number answers.
  - `pie_charts`: the `pie_chart` figure; `🚶 = ?` → the **fraction** of the whole that sector is
    (in lowest terms), `🚶 = ?%` → its **percentage** (type the number), `n = 40 → 🚶 = ?` → the
    **number** of people in that sector when `n` people were asked. The asked sector never has a
    `text`; the others may show their angle (`90°`) or percentage (`25%`), or nothing (then read
    the drawing: halves, quarters, eighths). Choice distractors are readable from the drawing
    (since cycle 24b): fractions in lowest terms strictly between 0 and 1 whose sector angles
    differ by at least 20° from each other and from the answer (never `1/8` next to `1/7`),
    percentages strictly between 0 and 100 at least 6 points apart, people counts strictly
    between 0 and `n`.
  - `probability_basic`: a bag `3 🔴, 5 🟦, 2 ⭐ → P(🟦) = ?` (take one counter without looking; 3
    red circles, 5 blue squares, 2 stars); a spinner `P(🔴) = ?` or `P(3) = ?` (figure
    `pie_chart` with `spinner: true`; the probability of a label = the total angle of its sectors
    ÷ 360); a die or a coin `🎲 → P = ?` (or `🎲 → P = ?%`), `🪙 → P = ?` with the event in the prompt (English
    forms: `getting a 4`, `an even number`, `an odd number`, `a number greater than 4`, `a number
    less than 3`, `a multiple of 3`, `a number that is not 6`, `a 7`, `a number from 1 to 6`,
    `heads`, `tails`). The answer is a fraction **in lowest terms** (`lowest_terms`; `5/10` is
    wrong for `1/2`), unless the expression ends in `= ?%` (type the percentage, `25`) or the prompt
    says "as a decimal" (`input: "decimal"`, `0.25`). Easiest level also: "How likely is it…?"
    with the five likelihood choices (see "Choice labels"); the expression is the same as above.
    **Likelihood words** (since cycle 24b): the probability of such a question is always exactly
    0 (`impossible`), exactly 1 (`certain`), exactly 1/2 (`even_chance`), 0.1 ≤ p ≤ 0.4
    (`unlikely`) or 0.6 ≤ p ≤ 0.9 (`likely`). Nothing strictly between 0.4 and 0.6 except exactly
    1/2 (so 4/7 is never asked) and nothing within 0.1 of 0 or 1 except 0 and 1 itself.
    **Distractors** (choice questions, since cycle 24b): a probability answer (fraction, decimal
    or percentage) only gets distractors of its own kind and in range: fractions in lowest terms
    in [0, 1] (never `5/4` or a bare `45`), decimals in [0, 1], percentages whole numbers 0–100.
  - `combined_events`: two (or three) independent experiments: `🪙 🎲 → n = ?` (how many
    possible outcomes; also `🎲 🎲`, `🪙 🪙`, `🪙 🪙 🪙`, `🪙 🪙 🎲`), `🪙 🎲 → P = ?` (`heads and a
    6`, `tails and an even number`), `🎲 🎲 → P = ?` (`a 6 on both dice`, `an even number on both
    dice`, `the same number on both dice`, `a total of 7`), `🪙 🪙 → P = ?` (`two heads`, `two
    tails`, `one head and one tail`), `🪙 🪙 🪙 → P = ?` (`three heads`);
    one counter `3 🔴, 5 🟦, 2 ⭐ → P = ?` with `🔴 or ⭐` in the prompt (mutually exclusive: add);
    two counters `5 🔴, 3 🟦 → P = ?` taken **with replacement** (prompt: "put it back") or
    **without replacement** ("without putting the first one back"), `both are 🔴`. Fractions in
    lowest terms (`lowest_terms`), counts are whole numbers.
  **Cycle 26 skills notation** (since cycle 26; five skills appended to worlds 2, 3, 5, 7, 8).
  Amounts of money are euros with 2 decimals and `.` then ` €` (`3.65 €`, `5.00 €`); clock times
  are `h:mm` on a **12-hour clock face** (hour 1–12, minutes always 2 digits: `3:05`, `12:40`;
  prompts never mention am/pm and never cross 12 o'clock in a duration); durations are `25 min`,
  `1 h 15 min`, `2 h`; units `mm`, `cm`, `m`, `km`, `g`, `kg`, `ml`, `l`, `min`, `h` after the
  number with a space (`3.5 m`, `750 ml`; no thousands separators: `2500 m`); points are
  `A(2, 3)` (a capital letter, then the coordinates) and images carry the prime **U+2032**
  (`A′`, `B′`); `a(n) = 3n + 2` is the n-th term of a sequence (`a(10)` = the 10th term). U+2212
  minus everywhere for negatives (`(−3, 2)`, `−2n + 20`). **Localized text vs canonical
  strings** (since cycle 26 QA): `prompt` and `explanation` are prose and already localized by the
  server (decimal comma in `es/eu/ca/gl`, point in `en`: `cuesta 12,98 €`; this holds for every
  skill, world 12 included); `expression`, `choices`, interactive `items` and `answer` always use
  the canonical `.` (`12.98 €`, `3.5 m`) and the client localizes their display. The image prime
  in figure labels, prompts, explanations and items is always U+2032 `′` (never `'` or `´`).
  Shapes, skill by skill:
  - `money_change` (world 2): `? €` with a `coins` figure and the prompt "How much money is
    there? Write it in euros." (the total of the drawn coins/notes, e.g. `2.75`); a total
    `1.25 € + 0.80 € = ?` (2–3 prices; the prompt names the things bought); change
    `5.00 € − 3.65 € = ?` (prompt: "You pay with a 5 € note for something that costs 3.65 €. How
    much change do you get?"; the first amount is always a note or coin paid, larger than the
    price); a number of coins `1.40 € ÷ 0.20 € = ?` ("How many 20-cent coins make 1.40 €?",
    `input: "integer"`, a whole answer). Money answers are `decimal`, written in `correct_answer`
    with 2 decimals (`1.35`, `3.00`) and compared **by value** (`1.35`, `1,35`, `1.350` are right;
    `3`, `3.0`, `3,00` are right for `3.00`). Money choices are plain amounts with 2 decimals
    (`2.75`), no `€`.
  - `time_clock` (world 3): `?` with a `clock` figure and "What time does the clock show?" (the
    time the hands show, `input: "time"`: easiest level on 5-minute steps, hardest level any
    minute); `+ 25 min = ?` / `− 40 min = ?` with a `clock` figure ("The clock shows the time
    now. What time will it be in 25 minutes?" / "What time was it 40 minutes ago?"): the start
    time is the clock; without a figure `3:40 + 25 min = ?`, `3:40 + 1 h 35 min = ?`,
    `4:10 − 50 min = ?` (`input: "time"`); a duration `2:45 → 4:10 = ? min` ("How many minutes
    is it from 2:45 to 4:10?"; the second time is later on the same clock face, never past
    12 o'clock; `input: "integer"`, minutes). Choice questions (clock reading) have times as
    choices (`3:45`, `9:15`, `4:45`, `3:09`) compared as text. Results of `+`/`−` wrap around the
    clock face: `11:40 + 30 min = 12:10`, `12:20 − 30 min = 11:50`.
  - `measurement_units` (world 5): a conversion `3.5 m = ? cm`, `1500 g = ? kg`,
    `750 ml = ? l`, `90 min = ? h`, `4500 mm = ? m`; mixed units `2 h 15 min = ? min`,
    `1.2 kg + 350 g = ? g`, `2 m − 35 cm = ? cm` (the answer in the unit after `?`). Factors:
    10 mm = 1 cm, 100 cm = 1 m, 1000 m = 1 km, 1000 mm = 1 m, 1000 g = 1 kg, 1000 ml = 1 l,
    60 min = 1 h. Answers are exact decimals (at most 3 decimal places; `0.25`), `input:
    "decimal"`, compared by value. Choice: either the number (choices are numbers) or, at the
    hardest level, "Which is the longest?" / "… the shortest?" / "… the heaviest?" / "… the
    lightest?" (lengths and masses only) with the expression listing the
    amounts `1.2 m, 115 cm, 1050 mm, 0.9 m` (all of one kind of quantity, all different) and the
    same strings as choices (compared as text).
  - `sequences` (world 7): next term `3, 7, 11, 15, ?`; a missing term `5, ?, 13, 17` (always at
    least 3 known terms, so the rule is clear); arithmetic sequences may go down and below zero
    (`8, 5, 2, −1, ?`); geometric sequences (each term multiplied by the same whole number, or
    divided by it with whole terms) `2, 6, 18, ?`, `80, 40, 20, ?` — a list is geometric only
    when it is not arithmetic; the n-th term `a(n) = 3n + 2 → a(10) = ?`; which term
    `a(n) = 3n + 2 = 47 → n = ?` (a whole n ≥ 1; prompt "For which position n is a(n) = 3n + 2 equal to 47?"); find the rule (choice)
    `5, 8, 11, 14 → a(n) = ?` with choices like `3n + 2`, `3n + 5`, `5n + 3`, `2n + 3`
    (compared as text; forms `3n`, `3n + 2`, `4n − 1`, `−2n + 20`; coefficient 1 written `n`).
    Answers whole numbers (`input: "integer"`).
  - `transformations` (world 8): `A(2, 3) → A′ = ?` (one point) or
    `A(1, 1), B(4, 1), C(1, 3) → B′ = ?` (a triangle; one vertex asked); the prompt says the
    transformation, English forms: "Translate A 4 units right and 1 unit down." ("1 unit",
    "N units"; `right`/`left` first, then `up`/`down`; one part may be missing: "Translate A 3
    units left."), "Reflect A in the x-axis." / "in the y-axis." / "in the line x = 2." / "in the
    line y = −1.", "Rotate A 90° clockwise about the origin." / "90° anticlockwise" / "Rotate A
    180° about the origin." (a triangle: "Reflect triangle ABC in the y-axis." …), then "What are
    the coordinates of A′?". The `graph` figure shows the grid (steps 1), the point(s) labelled
    `A` (or the triangle as a `polygons` entry with vertices `A`, `B`, `C`) and, for a line
    x = k / y = k (k ≠ 0), that line in `lines`; never the image. Answer: the image coordinates,
    `input: "point"`, `correct_answer` `(x, y)` in ASCII (`(3, -2)`). Choice questions have
    coordinate choices `(3, −2)` (U+2212, compared as text).
  **Everyday word problems** (since cycle 45, `problems_*`). The `prompt` is the whole question: a
  story of 2–3 sentences (about 200 characters at most) and what is asked, with its unit.
  `expression` is `""` and `figure` is `null`: show the prompt as a paragraph and no expression
  line. Numbers are written in the text (`3/4`, `25%` / `25 %` / `% 25`, `3.14` / `3,14`). `choice`
  questions ask which calculation (`24 − 9 − 3`, `400 − (400 × 25 ÷ 100)`, `2 × (60 + 30)`) or, in
  `problems_equations`, which equation (`3x + 5 = 26`) fits; exactly one is right. In the last third
  of a session a story may carry one number that is not needed. `explanation` gives a reason per step
  ("What is left: 45 − 18 = 27. In total: 27 + 12 = 39."; `problems_equations` writes the equation).
  The stories are a table in `backend/src/word_problems/` (how to add one: its module comment).
  **World 17 notation** (since cycle 46, "Algebra III"). Every typed answer is a whole number
  (`input: "integer"`, may be negative: offer `-`); equations and expressions use the notation of
  worlds 9 and 15 (`x^4`, `(x + 3)/(x − 2)`, `6/x`, `√(2x + 1)`); U+2212 minus. With several
  solutions the prompt or a condition in the expression says which one is asked.
  - `linear_systems_three`: `x + y + z = 6, y − z = 1, 2z = 4 → x = ?` (three equations, one per
    line; also with x + y, y + z, x + z only), prompt "Solve the system of equations"; `… → x + y + z = ?`
    "Find the sum of the three unknowns"; two equations alone, "Add the two equations to eliminate y.
    Which equation do you get?" (choices are equations).
  - `ruffini_division`: `(x^3 − 2x^2 − 5x + 8) ÷ (x − 3)` with the remainder, the quotient (choices),
    the number on the left of the table, the missing number of a `ruffini` table, or, with
    `+ kx` / `+ k`, the value of k that makes the division exact; `P(x) = x^3 − 4x^2 + x + 6` "Which of
    these numbers is a root of P(x)?" (choices).
  - `higher_degree_equations`: `x(x − 2)(x + 3) = 0`, `x^3 − 2x^2 − 5x + 6 = 0`, `x^4 … = 0`: the largest or
    the smallest solution, how many different real ones, all of them (choices `{−2, 1, 3}`), or the
    equation left after dividing by a known root (choices).
  - `biquadratic_equations`: `x^4 − 5x^2 − 36 = 0` (the same questions); `… → t = ?` the larger or smaller
    value of t = x^2; the equation in t (choices `t^2 − 5t − 36 = 0`).
  - `rational_equations`: `12/(x − 1) = 3`, `(x + 7)/(x − 1) = 3`, `6/(x + 1) = 4/(x − 1)`, `x + 6/x = 5`,
    `4/x + 6/(x + 1) = 4`, `(x^2 + x)/(x − 2) = 6/(x − 2)` (x = 2 is excluded): the solution, the value(s)
    x cannot take, the lowest common denominator, or which of two values is not a solution.
  - `irrational_equations`: `√(2x + 1) = 5`, `√(x + 3) + 2 = 7`, `√(3x − 2) = √(x + 8)`, `√(x + 6) = x`: the
    solution, how many real ones, the equation after squaring, or the false solution.
  - `nonlinear_systems`: `x + y = 7, xy = 12, x > y → x = ?`, `x + y = 7, x^2 + y^2 = 25, x > y → y = ?`,
    `x − y = 1, x^2 − y^2 = 7 → x = ?`, `y = x + 1, y = x^2 − 5, x > 0 → x = ?`; `y = …, y = …` how many
    solutions; the equation in x after substituting (choices).
  Match questions: `higher_degree_equations` (equation ↔ its solutions), `biquadratic_equations`
  (equation ↔ how many real solutions), `rational_equations` (equation ↔ the value x cannot take).
  **World 18 notation** (since cycle 48, "The study of functions"). Typed answers are whole numbers
  (`input: "integer"`), or `fraction` in finite limits and areas; they may be negative (offer `-`).
  `±∞` is never typed: those questions are choices with the texts `+∞`, `−∞` (U+2212), `0` and a number.
  Domains, intervals and regions are choices written as conditions (`x ≥ −2, x ≠ 1`, `−1 < x < 3`,
  `−1 ≤ x ≤ 2`). `y = f(x)` and `f(x) = ?` mean that the function is only given by its drawing.
  - `function_domain`: `f(x) = (x + 3)/(x − 2)` "Which value of x is not in the domain of f?", "Which
    values…" (choices `{−2, 3}`), "What is the domain of f?" with `√(x − 3)`, `1/√(x + 1)`, `ln(2x + 6)`,
    `(√(x + 2))/(x − 1)`, `(x + 1)/(x^2 + 4)`; `f(x) = … → x = ?` / `→ y = ?` the cuts with the axes.
  - `limits_infinity`: `lim x→−∞ (−2x^3 + 5x − 1) = ?`, `lim x→+∞ (6x^2 − x)/(2x^2 + 5) = ?`, and one-sided
    limits `lim x→2⁺ (x + 1)/(x − 2) = ?` (from the right), `lim x→2⁻ …` (from the left; the prompt says it
    in words too).
  - `asymptotes`: `f(x) = (2x + 1)/(x − 3) → x = ?` the vertical one (also when the other zero of the
    denominator is only a hole), `→ y = ?` the horizontal one; choices for the oblique one (`y = x + 2`) and for
    all of them (`x = −2, x = 2, y = 3`); `f(x) = ?` "The dashed lines are the asymptotes. Which function is
    drawn?" with a `graph`.
  - `growth_intervals`: `f(x) = x^2 − 4x + 1, x = 3` growing, falling, maximum or minimum there; the largest
    interval where f grows or falls (from the formula or from a `graph`); `f′(x) = 3(x − 1)(x − 4) → x = ?` the x of
    the maximum or minimum; `f(x) = … → y = ?` its y.
  - `curvature_inflection`: `f(x) = …, x = 1` how the graph opens there (or at the point A of a `graph`);
    the largest interval where it opens upwards or downwards; the x of the inflection point (from f or from
    `f″(x) = (x − 2)^2(x + 1)`), and the point itself (choices). The texts never say "concave" or "convex"
    (books use them with opposite meanings): always "opens upwards ∪ / downwards ∩".
  - `complete_graph`: which of the four graphs of a `graphs` figure is the function's; which function has the
    drawn `graph`; which statement about f, or about the drawn function, is true.
  - `area_between_curves`: `y = x^2, y = x + 2` (the x-axis is `y = 0`): between which values of x is the
    region, which integral gives its area (choices `∫_−1^2 (−x^2 + x + 2) dx`), and the area (`→ A = ?`).
  Match questions: `function_domain` (function ↔ its domain), `limits_infinity` (limit ↔ its value),
  `asymptotes` (function ↔ its horizontal or oblique asymptote).
  **Choice labels of world 18**: `all_reals`; `grows` `falls` `maximum` `minimum`; `opens_up` `opens_down`
  `inflection`; `graph_a` … `graph_d` ("Graph A" …, the letters of the `graphs` figure); and statements
  `kind:value` — `max:2`, `min:2`, `inflection:1`, `vertical:3`, `horizontal:−1`, `cuts_x:2`, `cuts_y:4`,
  `grows:x > 1`, `falls:−1 < x < 3`, `up:x > 1`, `down:x < 1` ("It has a maximum at x = 2" …). As always, every
  choice then has a label (plain ones their own text).
  **Linear programming notation** (since cycle 49, the last three skills of world 17). Inequalities are
  `2x + 3y ≤ 12`, `x > −2` or `y ≥ 2x − 1` (signs `≤ ≥ < >`, U+2212 minus, never `1x`); a system is a list
  `x ≥ 0, y ≥ 0, x + y ≤ 6, 2x + y ≤ 8` (show one per line; `x ≥ 0, y ≥ 0` may share one); points are
  `(4, −1)`; the function is `z = 3x + 2y`. Every region that is drawn or searched is bounded, its vertices are
  whole points and every inequality is one of its sides; the best value is at only one vertex. Typed answers:
  `integer` (may be negative) and `point`. A `?` alone means that the inequality is only given by its drawing.
  - `linear_inequalities_plane`: which of four points is (is not) a solution (never one on the border); "Is the
    point (3, 2) a solution…?" with its reason (choice keys below); which inequality is drawn (`graph`); which
    `graphs` drawing shows it; "How is this inequality drawn?" (keys below); `2x + 3y ≤ 12 → x = ?` where the border
    cuts an axis.
  - `feasible_region`: which point belongs to the region; which inequality a point does not meet; which
    `graphs` drawing is the region; `x ≥ 0, y ≥ 0, ?` which two inequalities complete the drawn region; the point
    where two borders meet (typed `point` or choices); which point is a vertex.
  - `linear_programming`: `z = 3x + 2y, (4, 1) → z = ?`; at which vertex (`A`, `B`… of the `graph`) z is greatest or
    least; the greatest or least value from the drawing (`z = 3x + 2y → z = ?`) or from the vertices
    (`(0, 0), (4, 0), (2, 4), z = 3x + 2y → z = ?`); the best point of `x ≥ 0, …, z = …` (choices); short
    problems: which inequality says a condition (`x ≥ 0, y ≥ 0, ?`), which is the objective function (`z = ?`),
    how many of each (choices `x = 4, y = 6`) and the best profit or cost in euros (typed). In the problems x, y ≥ 0.
  Match questions: `linear_programming` (point ↔ value of z).
  **Choice labels of linear programming**: `yes_inside` `yes_border` `no_border` `no_outside` ("Yes: it is on the
  border, and the border is included"…); `solid_with` `solid_without` `dashed_with` `dashed_without` ("Dashed border,
  and the side of (0, 0) is shaded"…); `graph_a` … `graph_d` as in world 18.
  **World 8 triangle angle sum notation** (since cycle 37, `triangle_angle_sum`). Angles are
  written with the angle sign U+2220 and the vertex letter of the figure, values in whole degrees
  with `°`; parts are separated by `, `; U+2212 minus. Shapes (the prompt in brackets):
  - a missing angle `∠A = 50°, ∠B = 60°, ∠C = ?` (the two known angles in vertex order, then the
    asked one, any vertex; "Find the angle marked ? (in degrees).");
  - a right triangle `∠A = 35°, ∠C = 90°, ∠B = ?` (the right angle always at C; "The triangle
    has a right angle at C. Find the angle marked ? …"; answer 90° − the given acute angle);
  - isosceles, apex C given `BC = CA, ∠C = 40°, ∠A = ?` (a base angle, `(180 − 40) ÷ 2`) or a
    base angle given `BC = CA, ∠A = 70°, ∠C = ?` (the apex, `180 − 2 × 70`); prompt "The
    triangle is isosceles: BC = CA. Find the angle marked ? …";
  - angles with x `∠A = x, ∠B = 2x, ∠C = x + 20, x = ?` (forms `x`, `kx`, `kx + b`, `kx − b`;
    "The angles of the triangle are written with x. Find x."; answer x, a whole number);
  - an exterior angle `∠A = 50°, ∠C = 60°, ∠CBD = ?` (D on AB extended beyond B; "Side AB is
    extended to D. Find the exterior angle ∠CBD marked ? (in degrees)."; answer ∠A + ∠C);
  - true/false `∠A = 50°, ∠B = 60°, ∠C = 80°` ("True or false? A triangle can have these three
    angles."), `choices` `["T", "F"]` with the true/false `choice_labels`; `T` exactly when the
    three angles add up to 180°. No figure.
  Answers are whole numbers (`input: "integer"`; choices are whole numbers, 4 of them). Easy
  positions ask missing angles and right triangles (multiples of 5); middle positions add
  isosceles triangles, true/false and any whole angles; the top positions ask angles with x,
  exterior angles and true/false. Angles are 10°–160° (true/false sets 5°–170°), never a
  degenerate triangle.
  **World 13 notation** (since cycle 27, "Coordinate geometry & vectors"). Points are written
  `A(2, −3)` (a capital letter, then the coordinates, U+2212 minus); vectors are lower-case
  letters `u`, `v` with their components in brackets, `u = (3, −1)`; the vector from A to B is
  `AB` in a vector question (`vectors_basic`, its components) and `|AB|` is its length; in
  `distance_midpoint`, `AB` is the length of the segment. `|u|` = the length (magnitude) of `u`,
  `u · v` = the dot product (U+00B7), `ku` = `u` multiplied by the number `k` (`3u`, `−2u`,
  `2u − 3v`). Lines are `y = mx + b` with whole numbers (`y = 2x + 3`, `y = −x + 4`, `y = 3x`,
  `y = x − 2`; coefficient 1 written `x`, −1 `−x`; `b = 0` left out). `m∥` / `m⊥` = the slope of
  a line parallel / perpendicular to the given one. Circles are `(x − a)^2 + (y − b)^2 = r^2`
  with the numbers worked out (`(x − 2)^2 + (y + 3)^2 = 25`, `x^2 + (y − 1)^2 = 16`,
  `x^2 + y^2 = 9`). Answers: lengths, slopes, intercepts, radii, dot products and `k` are
  numbers; midpoints, endpoints, centres and vectors are `(x, y)` (`input: "point"`, whole
  coordinates, `correct_answer` in ASCII `(3, -2)`); choices are compared as text. Shapes:
  - `distance_midpoint`: `A(1, 2), B(4, 6) → AB = ?` ("Find the length of AB."; exact whole
    lengths on the easier levels; at the hardest level also "… Round to 1 decimal place."
    (`input: "decimal"`, tolerance 0.05) or a choice "Find the exact length of AB." with
    choices such as `√34`, `√30`, `8`, `34` (a square root `√n` or a whole number, all different
    values)); `A(2, 3), B(6, −1) → M = ?` ("M is the midpoint of AB. What are the coordinates of
    M?", always whole coordinates); hardest level also `A(1, 2), M(3, 5) → B = ?` ("M is the
    midpoint of AB. What are the coordinates of B?").
  - `line_equations`: the slope `A(1, 2), B(3, 8) → m = ?` ("Find the slope m of the line
    through A and B."; whole numbers on the easiest level, then fractions and negatives;
    `correct_answer` in lowest terms, any equal value is right); the intercept `A(1, 5), B(3, 9)
    → b = ?` ("The line through A and B is y = mx + b. Find b.") or `m = 3, A(2, 1) → b = ?` ("A
    line with slope 3 passes through A. Its equation is y = mx + b. Find b."); a choice of
    equations with the same expressions ending in `→ y = ?` ("Which is the equation of the
    line …?", choices `y = 2x + 3`, `y = 3x + 2`, …); parallel and perpendicular slopes
    `y = 2x + 1 → m∥ = ?` / `y = 2x + 1 → m⊥ = ?` ("What is the slope of a line parallel
    (perpendicular) to this line?"; the given slope is a whole number ≠ 0, the answer a whole
    number or a fraction such as `-1/2`).
  - `circles_plane`: `(x − 2)^2 + (y + 3)^2 = 25 → C = ?` (the centre, a point) or `… → r = ?`
    (the radius, a whole number); `(x − 1)^2 + (y − 2)^2 = 25, P(4, 6) → ?` ("Is the point P
    inside, on or outside the circle?", choices `inside`, `on`, `outside` with `choice_labels`);
    `C(1, 2), P(4, 6) → r = ?` ("A circle has centre C and passes through P. Find its
    radius.", whole); `C(2, −3), r = 5 → ?` ("Which is the equation of the circle with centre C
    and radius r?", choices are circle equations).
  - `vectors_basic`: `u = (3, −1), v = (2, 4) → u + v = ?` (also `u − v`, `v − u`, `2u + v`,
    `2u − 3v`); `u = (3, −1) → 3u = ?` (also `−2u`); `A(1, 2), B(4, −1) → AB = ?` ("Find the
    vector AB (from A to B)."); hardest level also `u = (3, 1), u + v = (5, −2) → v = ?`. The
    answer is the vector's components `(x, y)`.
  - `vector_length_dot`: `u = (3, 4) → |u| = ?` and `A(1, 2), B(4, 6) → |AB| = ?` (whole
    lengths on the easier levels; hardest level "… Round to 1 decimal place.", `decimal`,
    tolerance 0.05); `u = (2, 3), v = (4, −1) → u · v = ?` (a whole number, may be negative);
    `u = (2, 3), v = (k, −4), u ⊥ v → k = ?` (the k that makes the dot product 0, whole); a choice
    `u = (2, 3), v ⊥ u → v = ?` ("Which vector is perpendicular to u?", choices are vectors
    `(3, −2)`, exactly one with dot product 0).
  **World 14 notation** (since cycle 28, "Exponentials, logarithms & series"). Used in
  `expression`, `choices`, match items, explanations, diagnosis messages and lesson
  expressions (U+2212 minus everywhere, `.` decimals in expressions):
  - **Powers** in caret form. A whole exponent ≥ 0 is written bare: `2^5`, `a^3`, `7^0`. A
    negative or fractional exponent, or one with a letter and more than one character, is in
    brackets: `2^(−3)`, `27^(1/3)`, `8^(−2/3)`, `2^(x + 1)`, `2^(3x)`, `2^(2x + 2)`; a bare
    letter exponent stays bare: `2^x`, `1.1^t`. A base that is a fraction or a negative number is
    in brackets: `(2/3)^2`, `(1/2)^(−3)`, `(1/2)^t`; a decimal base is bare: `1.1^t`, `0.9^t`;
    the letter `a` is "any positive number". A power of a power: `(3^2)^3`, `(a^(−2))^3`.
    Multiplication `×`, division `÷` (never `·` between powers). `?` as an exponent asks for it:
    `2^3 × 2^4 = 2^?`, `(a^2)^3 × a^(−4) = a^?` (the answer is the exponent). Render the caret
    exponent as a superscript (the brackets of a bracketed exponent dropped; a fractional
    exponent `1/3` as a small superscript fraction or as a root — the client's choice); read
    aloud "2 to the power of minus 3", "27 to the power of 1 over 3" (per language).
  - **Logarithms**: `log` + the base in Unicode subscript digits (U+2080–U+2089) + one space +
    the argument: `log₂ 8`, `log₁₀ 1000`, `log₉ 3`, `log₂₅ 5`. The argument is a whole number,
    a letter (`log₂ x`), or in brackets: a fraction `log₂ (1/8)`, a power `log₃ (9^4)`, an
    expression `log₂ (x − 1)`. A missing argument is `?`: `log₂ 4 + log₂ 8 = log₂ ?`. Render the
    base as a subscript; read aloud "log base 2 of 8" ("logaritmo en base 2 de 8", "8ren 2 oinarriko
    logaritmoa", "logaritme en base 2 de 8", "logaritmo en base 2 de 8"). `ln` (natural logarithm,
    `ln 7`, read "natural log of 7") and `ln 7 ÷ ln 2` appear **only as choices** (change of base;
    no calculator needed); the number `e` is never used.
  - **Functions of time** (`growth_decay`): `N(t) = 300 × 2^t`, `m(t) = 640 × (1/2)^t`,
    `A(t) = 2000 × 1.1^t` (one letter, `(t)`, `=`, the start amount, `×`, the factor `^t`).
  - **Series**: the first terms of a sequence and `…` (U+2026) — `3, 7, 11, … → S(10) = ?`
    (`S(n)` = the sum of the first n terms) and `8, 4, 2, … → S(∞) = ?` (the sum to infinity);
    a written-out sum `5 + 8 + 11 + … + 50 = ?` (all its terms, from the first to the last).
  Shapes (the expression ends with ` → … = ?` or ` = ?`; the prompt says what to do):
  - `powers_exponent_rules`: `2^3 × 2^4 = 2^?`, `5^8 ÷ 5^2 = 5^?`, `(3^2)^3 = 3^?` (bases 2, 3,
    5, 7, 10 or `a`; easiest level whole exponents ≥ 1; then negative exponents
    `a^3 × a^(−5) = a^?`, `(a^(−2))^3 = a^?`; hardest `(a^2)^3 × a^(−4) = a^?`) — prompt "Write
    the result as a single power: what is the missing exponent?", `input: "integer"`; values
    `2^(−3) = ?`, `(2/3)^(−2) = ?`, `10^(−2) = ?` (middle level) and `27^(1/3) = ?`,
    `8^(2/3) = ?`, `16^(−3/4) = ?` (hardest) — prompt "Work out the value.", `input: "fraction"`
    (`1/8`, `9/4`, `3`). Choices are numbers (`1/8`, `−8`, `8`, `−1/8`).
  - `log_basics`: `log₂ 8 = ?`, `log₁₀ 1000 = ?` (easiest; bases 2, 3, 4, 5, 10, value 0–5);
    `log₂ (1/8) = ?` (negative), `log₉ 3 = ?` (`1/2`), `log₃ (9^4) = ?` (power rule),
    `log₂ 4 + log₂ 8 = log₂ ?`, `log₂ 40 − log₂ 5 = log₂ ?` (product / quotient rule, the missing
    argument, `integer`); hardest also `log₆ 4 + log₆ 9 = ?`, `log₂ 40 − log₂ 5 = ?` (a whole
    value), `log₈ 32 = ?` (`5/3`: both are powers of 2) and the change-of-base choice
    `log₂ 7 = ?` ("Which expression is equal to log₂ 7?", choices `ln 7 ÷ ln 2`, `ln 2 ÷ ln 7`,
    `ln 7 − ln 2`, `7 ÷ 2`, compared as text). Prompt "Work out the logarithm." / "Use the rules
    of logarithms: what is the missing number?".
  - `exponential_equations`: `2^x = 32 → x = ?` (easiest); `4^x = 8 → x = ?` (rewrite both
    sides with the same base: `3/2`), `9^x = 1/27 → x = ?` (`-3/2`), `2^(x + 1) = 16 → x = ?`,
    `log₂ x = 5 → x = ?` (`32`), `log₃ x = −2 → x = ?` (`1/9`); hardest `8^x = 4^(x + 1) → x = ?`,
    `log₂ (x − 1) = 3 → x = ?`, and the choice `3^x = 7 → x = ?` ("Solve. Which is the exact
    value of x?", choices `log₃ 7`, `log₇ 3`, `7/3`, `log₃ 4`, compared as text; exactly one is
    right). Prompt "Solve for x.".
  - `growth_decay`: the value at a time `N(t) = 300 × 2^t → N(4) = ?` (the prompt tells the story:
    "A colony of 300 bacteria doubles every hour. N(t) is the number of bacteria after t hours.
    How many are there after 4 hours?"; factors `2`, `3`, `(1/2)` on the easiest level with whole
    results; then percentage factors over 2 periods `A(t) = 2000 × 1.1^t → A(2) = ?` (factors
    1.1, 1.2, 1.3, 0.9, 0.8, 0.7; whole results); hardest level `m(t) = 200 × 0.9^t → m(5) = ?`
    with "… Round to 1 decimal place." (`decimal`, tolerance 0.05; factors 1.02–1.08 and
    0.85–0.98)); the percentage per period `A(t) = 500 × 1.08^t → ?%` ("By what percentage does
    A grow each year?" / "… decrease each year?"; the answer is positive: 8 for 1.08, 15 for
    0.85); the time `N(t) = 300 × 2^t, N(t) = 4800 → t = ?` ("After how many hours …?", a whole
    number). Units are in the prompt only.
  - `series_sums`: arithmetic `3, 7, 11, … → S(10) = ?` (easiest; three first terms shown),
    decreasing or negative `20, 17, 14, … → S(12) = ?`, the written-out sum
    `5 + 8 + 11 + … + 50 = ?` (count the terms first) and geometric `2, 6, 18, … → S(5) = ?`
    (ratio 2, 3 or −2; whole sums); hardest also the sum to infinity `8, 4, 2, … → S(∞) = ?`,
    `9, −3, 1, … → S(∞) = ?` (ratio between −1 and 1, `fraction` answer such as `27/4`, three
    whole first terms). Prompts "Find the sum of the first 10 terms." / "Find the sum." / "Find
    the sum to infinity.". The n-th term itself is never asked (that is `sequences`).
  **World 15 notation** (since cycle 29, "Advanced calculus"). Builds on "Worlds 9–11 notation"
  (polynomials `x^3 − 2x^2 + 5`, juxtaposed brackets multiply, `f(x) = …`, ` → ` separates what
  is given from what is asked, U+2212 minus, `.` decimals in expressions). Used in `expression`,
  `choices`, match items, explanations, diagnosis messages and lesson expressions:
  - **Derivatives**: prime U+2032 `f′(x)`, `f′(2)`, `A′(x)`, `u′`, `v′`; second derivative
    U+2033 (double prime) `f″(x)`, `A″(x)` (explanations and lessons only). Never ASCII `'`.
    Read aloud "f prime of x" / "f double prime of x" (each language its usual wording, e.g.
    es "f prima de x", "f segunda de x").
    `dy/dx` (also `dy/dx = 6x^2` in expressions) is the derivative of y with respect to x: render
    it as a stacked fraction or inline, read "d y by d x" ("de y de x", "dy dx", "d y d x",
    "de y de x"). The letter `C` is the constant of integration.
  - **Products and quotients of polynomials**: `(2x + 1)(x − 3)`, `x^2(3x − 1)`,
    `(x^2 + 1)(2x − 3)` (side by side = multiply); a quotient is `A/B` where `A` and `B` are each a
    bracketed polynomial, a whole number or a power of a bracket: `(2x + 1)/(x − 3)`,
    `(x^2 + 1)/(x + 2)`, `7/(x + 2)^2`, `−7/(x + 2)^2`, `(x^2 + 4x − 1)/(x + 2)^2`. The `/`
    divides exactly the operand on its left by the operand on its right (render as a stacked
    fraction or inline; the client's choice).
  - **Chain rule forms**: a power of a bracket `(3x + 1)^4`, `(x^2 + 3)^3`; a coefficient before
    a power of a bracket `12(3x + 1)^3`, `6(2x − 5)^2`, `6(2x − 5)` (exponent 1 not written);
    square roots of a bracket `√(2x + 1)`, `√(x^2 + 9)` (the root covers the bracket).
    **Exponentials and logarithms** appear **only as choices** of `chain_rule` and
    `differential_equations_intro`: `e` is Euler's number, `e^x`, `e^(3x)`, `e^(−2x)`,
    `e^(3x − 1)` (a letter exponent in brackets unless it is the bare `x`), `3e^(3x)`,
    `−2e^(−2x)` (a coefficient before `e`), `e^(3x)/3`, `−e^(−2x)/2` (divided by a number),
    `ln(2x + 1)` (natural logarithm of a bracket, no space), `2/(2x + 1)`, `(2x + 1)/2`, `2/x`.
    Read `e^(3x)` "e to the power of 3x", `ln(2x + 1)` "natural log of 2x plus 1".
  - **Integrals and areas**: `∫_a^b (…) dx` as in world 11 (limits whole numbers, U+2212 for
    negatives `∫_−1^2`), render the limits as subscript/superscript of `∫`; read "the integral
    from 0 to 2 of … d x" (per language). A region is written `y = x^2 − 4, 0 ≤ x ≤ 3`
    (U+2264 `≤`): between the curve and the x-axis from x = 0 to x = 3; two curves
    `y = x^2, y = 2x` enclose a region between their two crossing points. `A` = the area.
  - **Optimisation models**: a function of x with its domain: `A(x) = x(60 − 2x), 0 < x < 30`,
    `V(x) = x(30 − 2x)^2, 0 < x < 15`, `V(x) = x(24 − 2x)(9 − 2x), 0 < x < 4.5`,
    `C(x) = 2x^2 − 40x + 500, x > 0`, `P(x) = −x^3 + 15x^2 − 48x + 10, 0 < x < 10` (letters
    `A` area, `V` volume, `C` cost, `P` profit; units only in the prompt).
  - **Differential equations**: `dy/dx = 6x^2, y(0) = 5` (an equation and a starting value
    y(x₀) = y₀), `dy/dx = 3y` (the rate is 3 times y), solutions `y = 2x^3 + 5`,
    `y = 5e^(3x)`, `y = x^2 + 3x`.
  Shapes (the expression ends with ` → … = ?`; the prompt says what to do):
  - `product_quotient_rule`: values `f(x) = (2x + 1)(x − 3) → f′(2) = ?`,
    `f(x) = x^2(3x − 1) → f′(1) = ?` (easiest), `f(x) = (x^2 + 1)(2x − 3) → f′(−1) = ?`,
    `f(x) = (2x + 1)/(x − 3) → f′(4) = ?` (`-7`), `f(x) = (x^2 + 1)/(x + 2) → f′(1) = ?`
    (`4/9`) — prompts "Use the product rule: work out the value of the derivative." / "Use the
    quotient rule: work out the value of the derivative.", `input: "fraction"`; hardest also the
    expression choice `f(x) = x^2(4x + 1) → f′(x) = ?` (choices are polynomials
    `12x^2 + 2x`, `8x`, `8x^2 + 2x`, `4x^3 + x^2`) or `f(x) = (3x − 1)/(x + 2) → f′(x) = ?`
    (choices `7/(x + 2)^2`, `−7/(x + 2)^2`, `7/(x + 2)`, `3`), prompt "Use the product rule:
    which is the derivative?" / "Use the quotient rule: which is the derivative?", compared as
    text, exactly one right.
  - `chain_rule`: values `f(x) = (3x + 1)^4 → f′(0) = ?` (easiest), `f(x) = (x^2 + 3)^3 →
    f′(1) = ?`, `f(x) = √(2x + 1) → f′(4) = ?` (`1/3`), `f(x) = √(x^2 + 9) → f′(4) = ?`
    (`4/5`) — prompt "Use the chain rule: work out the value of the derivative.",
    `input: "fraction"`; hardest also the expression choice ("Use the chain rule: which is the
    derivative?") `f(x) = (2x − 5)^3 → f′(x) = ?` (choices `6(2x − 5)^2`, `3(2x − 5)^2`,
    `6(2x − 5)^3`, `2(2x − 5)^2`), `f(x) = e^(3x) → f′(x) = ?` (choices `3e^(3x)`, `e^(3x)`,
    `e^(3x)/3`, `3e^(3x − 1)`), `f(x) = ln(2x + 1) → f′(x) = ?` (choices `2/(2x + 1)`,
    `1/(2x + 1)`, `(2x + 1)/2`, `2/x`), compared as text.
  - `optimisation`: word problems; the prompt tells the story and says whether the largest or
    the smallest value is wanted and which is asked: the x of the optimum (`… → x = ?`) or the
    optimal value itself (`… → A = ?`, `V = ?`, `C = ?`, `P = ?`). Models: a fenced field
    `A(x) = x(20 − x), 0 < x < 20` (fence all round) or `A(x) = x(60 − 2x), 0 < x < 30` (against a
    wall, three sides fenced), an open box from a square sheet `V(x) = x(30 − 2x)^2, 0 < x < 15`
    or a rectangular sheet `V(x) = x(24 − 2x)(9 − 2x), 0 < x < 4.5` (whole-number cut x), a cost
    `C(x) = 2x^2 − 40x + 500, x > 0` (smallest), a profit
    `P(x) = −x^3 + 15x^2 − 48x + 10, 0 < x < 10` (largest; it also has a minimum inside the
    domain). Whole-number answers, `input: "integer"`; choices are numbers.
  - `area_under_curve`: `y = x^2 + 1, 0 ≤ x ≤ 3 → A = ?` (easiest: the curve stays above the
    axis), `y = x^2 − 4, 0 ≤ x ≤ 3 → A = ?` (the curve crosses the x-axis inside the interval:
    split at the root, every part counts positive: `23/3`), `y = x^2 − 4x, 0 ≤ x ≤ 4 → A = ?`
    (all below the axis: `32/3`), hardest also two curves `y = x^2, y = 2x → A = ?` (a parabola
    and a line, the region between their crossing points: `4/3`). Prompts "Find the area
    between the curve and the x-axis." / "Find the area enclosed between the two graphs.",
    `input: "fraction"` (an area is never negative); choices are numbers.
  - `differential_equations_intro`: `dy/dx = 6x^2, y(0) = 5 → y(2) = ?` (integrate, find C
    from the starting value, then the value: `21`), `dy/dx = 3x^2 − 4x, y(1) = 2 → y(3) = ?`,
    hardest answers may be fractions (`dy/dx = x^2 + 1, y(0) = 2 → y(2) = ?` → `20/3`) — prompt
    "Integrate to find y, use the starting value to find C, then work out the value.",
    `input: "fraction"`; the choice `dy/dx = 3y, y(0) = 5 → y = ?` ("Which function solves the
    differential equation with this starting value?", choices `y = 5e^(3x)`, `y = 3e^(5x)`,
    `y = 5 + 3x`, `y = 5e^x`; the rate may be negative: `y = 50e^(−2x)`) and the choice
    `dy/dx = 2x + 3 → y = ?` ("Which function is a solution of the differential equation?",
    choices `y = x^2 + 3x`, `y = 2`, `y = 2x^2 + 3x`, `y = 2x + 3`: exactly one whose
    derivative is the right-hand side; any constant would do, the right choice is written with
    C = 0), compared as text.

  **World 16 notation** (since cycle 30, "Logic, sets & matrices"). Used in `expression`,
  `choices`, match items, explanations, diagnosis messages and lesson expressions. U+2212 minus
  for negative numbers everywhere except where an ASCII answer format is stated.
  - **Sets**: set names are capital letters `A`, `B`, `C` (never `T` or `F`); `U` is the
    universal set. A set is listed in braces, elements ascending, separated by `, `:
    `{1, 3, 5}`; the empty set is `∅` (U+2205). Operations (always with spaces around the
    symbol): union `A ∪ B` (U+222A), intersection `A ∩ B` (U+2229), difference `A ∖ B`
    (U+2216, "A minus B": the elements of A that are not in B), complement `A′` (prime U+2032
    right after the set name or a bracket: `A′`, `(A ∪ B)′`: everything in U that is not in the
    set). `n(A)` = the number of elements of A (`n(A ∩ B)`, `n((A ∪ B)′)`). Brackets group:
    `A ∩ (B ∪ C)`, `(A ∩ B) ∖ C`. Membership `∈`, `∉` and subset `⊂` appear only in lessons and
    explanations. Read aloud e.g. "A union B", "A intersection B", "A minus B", "the complement
    of A", "n of A" (each language its usual wording: es "A unión B", "A intersección B",
    "A menos B", "el complementario de A", "cardinal de A"). The universal set appears in the
    expression only when a complement is asked or `n(U)` is given.
  - **Logic**: statements are the lower-case letters `p`, `q`, `r`; connectives `¬p` (U+00AC,
    "not p", written straight before the letter or bracket), `p ∧ q` (U+2227, "p and q"),
    `p ∨ q` (U+2228, inclusive "p or q"), `p → q` (U+2192, "if p then q"), `p ↔ q` (U+2194,
    "p if and only if q"), `≡` (U+2261, "is equivalent to": same truth table). Binary
    connectives are always bracketed except at the top level, so no precedence rule is needed:
    `(p ∧ ¬q) → r`, `¬(p ∨ q)`. **Truth values** in `expression`, choices, match items and
    `correct_answer` are the canonical letters `T` (true) and `F` (false); they only ever occur in
    `logic_truth_tables` questions (no set or matrix is ever called `T` or `F`). The client shows
    them with **one notation per language**: en `T`/`F`, es `V`/`F` (verdadero/falso), eu `E`/`F`
    (egia/faltsua), ca `V`/`F` (vertader/fals), gl `V`/`F` (verdadeiro/falso), and reads them as
    the words ("true"/"false", "verdadero"/"falso", "egia"/"faltsua", "vertader"/"fals",
    "verdadeiro"/"falso"). The server writes these localized letters itself in every L10n text
    (prompts, explanations, diagnosis messages, lessons). A row of truth values is written
    `T, F, F, T`.
  - **Matrices**: a matrix is written row by row in square brackets, rows separated by `, `:
    `[[1, 2], [3, 4]]` (2 × 2), `[[2, −1, 0], [3, 4, 1]]` (2 rows, 3 columns); entries are
    whole numbers or fractions `3/5`, `−7/10` (U+2212 in expressions and choices). Render as a
    bracketed grid; read "2 by 2 matrix, row 1: 1, 2; row 2: 3, 4". Names `A`, `B` (`A = [[…]]`).
    Operations: `A + B`, `A − B`, `3A`, `−2A`, `2A − 3B` (a number before a matrix multiplies
    every entry), product `AB` (side by side, row × column), `BA`, transpose `Aᵀ` (U+1D40
    modifier capital T: rows become columns), inverse `A⁻¹` (U+207B U+00B9), determinant
    `det(A)` (read "the determinant of A"). An **entry** is written with subscript digits row
    first, then column: `(A + B)₂₁` = the entry in row 2, column 1 of A + B; also `(AB)₁₂`,
    `(3A)₂₂`, `(Aᵀ)₁₂`, `(A⁻¹)₂₁` (the prompt also says "row 2, column 1" in words). A size is
    `2 × 3` (rows × columns, U+00D7): `A: 2 × 3, B: 3 × 2 → AB = ?` asks the size of AB.
    Unknowns `x`, `y` and a parameter `k` may appear (`A = [[k, 2], [3, 6]]`,
    `2x + y = 5, x − 3y = −1`).
  Shapes (the expression ends with ` → … = ?` except where stated; the prompt says what to do):
  - `sets_venn`: **set operations** `U = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10}, A = {1, 2, 5, 8},
    B = {2, 3, 5} → A ∪ B = ?` (also `A ∩ B`, `A ∖ B`, `B ∖ A`, `A′`, `B′`, `(A ∪ B)′`; `U = …`
    only with complements), prompt "Which set is it?", choices are sets (`{1, 2, 3, 5, 8}`,
    `{2, 5}`, `∅`, …, compared as text, exactly one right); or the **count** `… → n(A ∪ B) = ?`
    (`input: "integer"`). **Venn regions** (a `venn` figure, see "Figures"): the region asked is
    named in the expression and shows `"?"` in the figure, a total is given: `n(A) = 13 →
    n(A ∖ B) = ?` (only A), `n(A) = 13 → n(A ∩ B) = ?`, `n(B) = 9 → n(B ∖ A) = ?`,
    `n(U) = 30 → n((A ∪ B)′) = ?`; three sets `n(A) = 20 → n(A ∩ B′ ∩ C′) = ?` (only A: the
    other regions of A are printed). **Counting problems** (inclusion–exclusion; the prompt tells
    what A, B, C are, e.g. "A = pupils who play football"): `n(U) = 30, n(A) = 18, n(B) = 12,
    n(A ∩ B) = 5 → n((A ∪ B)′) = ?` (neither), `… → n(A ∪ B) = ?`, `n(A) = 18, n(B) = 12,
    n(A ∪ B) = 25 → n(A ∩ B) = ?`; three sets `n(A) = 20, n(B) = 18, n(C) = 15, n(A ∩ B) = 7,
    n(A ∩ C) = 5, n(B ∩ C) = 4, n(A ∩ B ∩ C) = 2 → n(A ∪ B ∪ C) = ?` (optionally starting with
    `n(U) = 50, ` and asking `n((A ∪ B ∪ C)′)`). Whole-number answers, never negative,
    `input: "integer"`. **Shaded region** (a `venn` figure with `shaded` and no counts): the
    expression names the sets drawn, `A, B` or `A, B, C` (no `= ?`), prompt "Which set is
    shaded?", choices set expressions `A ∩ B`, `A ∪ B`, `A ∖ B`, `B ∖ A`, `A′`, `B′`,
    `(A ∪ B)′`, `(A ∩ B)′` (two sets) or `A ∩ (B ∪ C)`, `(A ∩ B) ∪ C`, `A ∪ (B ∩ C)`,
    `(A ∪ B) ∩ C`, `(A ∩ B) ∖ C`, `A ∩ B ∩ C` (three sets), compared as text, exactly one
    describes the shaded regions.
  - `logic_truth_tables`: **evaluate** `p = T, q = F: (p ∧ ¬q) → q` (the values, a colon, the
    statement; no `= ?`), prompt "Is the statement true or false for these values?", a choice
    with `choices` `["T", "F"]` (always these two, in this order) and `choice_labels` (see
    "Choice labels"); three letters `p = T, q = F, r = T: …` on harder tiers. **Equivalence**
    `¬(p ∧ q) ≡ ?`, `p → q ≡ ?`, prompt "Which statement is equivalent (same truth table)?",
    choices statements (`¬p ∨ ¬q`, `¬p ∧ ¬q`, `q → p`, `¬q → ¬p`, …), compared as text, exactly
    one equivalent. **Count** the expression is a statement alone, e.g. `(p ∧ q) → r`, prompt
    "Make its truth table with every combination of p, q, r (8 rows): in how many rows is it
    true?" (or "… p and q (4 rows) …" for two letters), `input: "integer"`.
  - `matrix_operations`: `A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]] → A + B = ?`, `A − B`,
    `2A − 3B`, `A + 2B`; one matrix `A = [[…]] → 3A = ?`, `→ Aᵀ = ?` (2 × 2 and 2 × 3, a 2 × 3
    transposes to 3 × 2): prompt "Work out the matrix.", `input: "matrix"` (see below) or, on
    choice positions, choices that are matrices (compared as text). **Entries**:
    `… → (A + B)₂₁ = ?`, `(A − B)₁₂`, `(3A)₂₂`, `(Aᵀ)₁₂`, `(2A − 3B)₁₁`, prompt "Work out the
    entry in row 2, column 1.", `input: "integer"`.
  - `matrix_multiplication`: `A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]] → AB = ?` (2 × 2 by
    2 × 2, also `BA`) and `A = [[1, 2, −1], [3, 1, 2]], B = [[2, 1], [1, −3], [4, 2]] → AB = ?`
    (2 × 3 by 3 × 2 gives 2 × 2), `input: "matrix"`, or entries `→ (AB)₂₁ = ?`
    (`input: "integer"`). **Size** `A: 2 × 3, B: 3 × 4 → AB = ?`, prompt "What size is the
    product AB? Choose “not defined” if it cannot be worked out.", choices sizes `2 × 4`,
    `3 × 3`, `4 × 2`, … and the key `not_defined` (with `choice_labels`), exactly one right.
    **AB ≠ BA** (hardest): `A = …, B = … → AB = ?` with matrix choices that include BA and the
    entry-by-entry product (exactly one is AB).
  - `determinants_systems`: `A = [[3, 1], [2, 4]] → det(A) = ?` (2 × 2; hardest also 3 × 3
    `A = [[1, 2, −1], [3, −1, 2], [2, 1, 1]] → det(A) = ?`, by cofactors along the first row),
    `input: "integer"`; **invertibility** `A = [[k, 2], [3, 6]] → k = ?`, prompt "For which value
    of k is A not invertible (det(A) = 0)?", `input: "integer"`; **inverse entries**
    `A = [[4, 7], [2, 6]] → (A⁻¹)₁₂ = ?` (`input: "fraction"`: `-7/10`) and the whole inverse
    `→ A⁻¹ = ?` (hardest, `input: "matrix"` with fraction entries); **systems**
    `2x + y = 5, x − 3y = −1 → x = ?` (or `y = ?`), prompt "Solve the system with Cramer’s rule
    (or the inverse matrix).", `input: "fraction"` (whole numbers or fractions such as `-3/7`).
    Every skill also sends `choice` questions (numbers, sets, statements, matrices or sizes).

  **Interactive questions (since cycle 21).** Besides typing and choosing, a question can ask to
  **match** (relate items), **order** (sort items) or **place a value on a number line**. They
  appear in some existing skills (same maths, different answer format), in every session kind
  (practice, mistakes, exams, duels, daily challenge) and in every review. For them
  `kind` = `input` = `"match"` | `"order"` | `"number_line"`, `choices` is `null`, `figure` is
  `null`, and exactly one of the fields below is present (the one named like the kind).
  Item and label strings use the practice notation that MathText renders (`3/4`, `x^2`, `√49`,
  `π`, `25%`, `sin 30°`, U+2212 `−5`); they never contain user text.
  `expression` may be `""` (nothing to show besides the prompt and the widget) or carry context:
  the definitions for a match (`x = 3`, `f(x) = 3x − 2`), or the value to place on a number line
  (`3/4`, `−3 + 5`, `■■■□□`, `7, ?`). Answers are strings, like every other answer.
  - `kind: "match"` — `"match": {"left": ["7 × 8", "6 × 9", "4 × 7"], "right": ["54", "28", "56"]}`:
    3–4 items in each list (same length), `right` shuffled (never in partner order). Every left
    item has exactly one partner on the right (no two right items have the same value).
    **Answer**: for each left index in order, the index of its right partner, comma-separated,
    no spaces: `"2,0,1"` (left 0 ↔ right 2, left 1 ↔ right 0, left 2 ↔ right 1). Every right
    index used exactly once.
  - `kind: "order"` — `"order": {"items": ["3/4", "1/2", "5/6", "1/3"], "direction": "asc" | "desc"}`:
    3–5 items, shuffled (never already sorted, either way), all values distinct (no ties). The
    prompt says what to do ("Order from smallest to largest" for `asc`, "… largest to smallest"
    for `desc`). **Answer**: the item indices in the asked order, comma-separated, no spaces:
    `"3,1,0,2"` (first the item that goes first).
  - `kind: "number_line"` — `"number_line": {"min": "0", "max": "1", "step": "1/4", "labels": ["0", "1/2", "1"]}`:
    the line from `min` to `max` with a tick at every `min + k·step` (k = 0, 1, …; `max` is
    always a tick; at most 21 ticks). `min`, `max`, `step` and `labels` are ASCII number strings
    (whole numbers `-2`, decimals with `.` `0.6`, fractions `a/b` `3/4`; ASCII `-` for negatives,
    show it as `−`). `labels` = the tick values to print (always includes `min` and `max`); a
    label names its tick **by value** (`1/2` labels the tick 2/4). **Answer**: the value of the
    chosen tick as a number string, compared by value: `"3/4"`, `"6/8"` and `"0.75"` are the
    same tick (`,` is accepted as the decimal separator, `-` or `−` for negatives). The target
    is always a tick and never a printed label.
  - **Malformed answers** → 400 `invalid_answer` (new code), the question is **not** consumed
    (no XP, no mistake recorded, it can still be answered): match/order — not a comma-separated
    list of whole numbers, wrong count, an index repeated or out of range, an empty answer `""`; number_line — not a
    number, outside `min`…`max` or not exactly on a tick. (Malformed answers to the other kinds
    keep returning `validation_error`, unchanged.) A well-formed but wrong arrangement is simply
    wrong. These answers are never read as decimals (`"1,0"` is the list 1, 0, not 1.0).
  - **Feedback / review**: `correct_answer` uses the same encoding (`"2,0,1"`, `"3,1,0,2"`,
    `"3/4"`), so the UI can show the correct arrangement; `your_answer` is the answer as sent
    (trimmed). `explanation` (when the session kind shows one) lists the correct pairs / order /
    value in maths notation in all 5 languages; `diagnosis` is always `null` for these kinds.
    As for every question, the correct answer is only sent after answering (or after finishing);
    in exam, daily and duel runs the per-answer response has `correct_answer: null` for every kind
    and the review shows it.
  - **Where** (skill → interactive kinds): `count_to_20`, `before_after`, `fraction_of_shape`,
    `add_sub_integers` → number_line; `decimals_fractions` → order or number_line;
    `compare_numbers`, `place_value`, `compare_fractions`, `compare_integers`, `powers`,
    `square_roots` → order; `times_tables_2_5_10`, `times_tables`, `division_facts`,
    `equivalent_fractions`, `percent_to_fraction_decimal`, `evaluate_expressions`,
    `one_step_equations`, `function_values`, `special_angles`, `derivative_power_rule` → match;
    since cycle 24: `mean_median_mode` → order (the data values); `probability_basic` → match
    (each counter of the bag in `expression`, e.g. `3 🔴, 5 🟦, 2 ⭐`, with its probability;
    left items are the counters `🔴`, right items fractions in lowest terms), order (the counters
    of the bag from least likely to most likely: `direction: "asc"`, prompt "Order from least
    likely to most likely") or number_line (place `P(🟦)` of the bag in `expression`, e.g.
    `3 🔴, 5 🟦, 2 ⭐ → P(🟦)`, on a 0…1 line whose step is 1 ÷ the number of counters);
    `combined_events` → match (each experiment, e.g. `🪙 🎲`, with its number of possible
    outcomes, e.g. `12`). World 12 interactive items may be emoji (the counters, experiments).
    Since cycle 26: `money_change` → match (coins/notes `2 € + 0.50 € + 0.20 €` with their total
    `2.70 €`) or order (prices `1.05 €`, `0.95 €`, … with the prompt "Order the prices from
    cheapest to most expensive", `asc`); `time_clock` → match (`3:40 + 25 min` with the end time
    `4:05`) or order (durations `1 h 5 min`, `70 min`, `45 min`, `1 h 20 min`, shortest first,
    `asc`, prompt "Order from shortest to longest"); `measurement_units` → match (`3 km` with
    `3000 m`) or order (amounts of one quantity in mixed units, `1.2 m`, `115 cm`, `1050 mm`,
    smallest first, `asc`); `sequences` → match (a sequence `5, 8, 11` with its rule `3n + 2`) or
    number_line (place the next term; `expression` the sequence `4, 7, 10, ?`);
    `transformations` → match (prompt e.g. "Reflect each point in the x-axis. Match each point
    with its image."; left `A(2, 3)`, right `(2, −3)`). Items use the notation of "Cycle 26 skills
    notation".
    Since cycle 27: `line_equations` → match (lines `y = 2x + 1` with their slopes `2`, "Match
    each line with its slope."); `vectors_basic` → match (`expression` `u = (3, −1), v = (2, 4)`,
    left `u + v`, `u − v`, `2u`, …, right the vectors `(5, 3)`, "Match each calculation with its
    vector."); `vector_length_dot` → match (left vectors `(3, 4)`, right their lengths `5`,
    "Match each vector with its length."). Items use the "World 13 notation".
    Since cycle 28: `powers_exponent_rules` → match (left powers `2^(−3)`, `27^(1/3)`, `5^0`,
    right their values `1/8`, `3`, `1`, "Match each power with its value."); `log_basics` → match
    (left `log₂ 8`, `log₁₀ 100`, `log₉ 3`, right `3`, `2`, `1/2`, "Match each logarithm with its
    value."); `exponential_equations` → match (left equations `2^x = 8`, `3^x = 1/9`, right the
    solutions `3`, `−2`, "Match each equation with its solution x."). All values different;
    items use the "World 14 notation". `growth_decay` and `series_sums` have no interactive
    questions.
    Since cycle 29: `product_quotient_rule` → match (left products `x^2(x + 3)`,
    `(x + 1)(x − 2)`, `x(2x − 5)`, right their derivatives as polynomials `3x^2 + 6x`, `2x − 1`,
    `4x − 5`, "Match each function with its derivative."); `chain_rule` → match (left powers of
    brackets `(2x + 1)^3`, right their derivatives `6(2x + 1)^2`, same prompt);
    `area_under_curve` → match (left definite integrals `∫_0^2 (3x^2) dx`, `∫_1^3 (2x + 1) dx`,
    right their values `8`, `10`, "Match each integral with its value."). All right items
    different; items use the "World 15 notation". `optimisation` and
    `differential_equations_intro` have no interactive questions.
    Since cycle 30: `sets_venn` → match (`expression` the sets, e.g. `A = {1, 2, 5}, B = {2, 3}`
    (with `U = …` when a complement is a left item); left operations `A ∪ B`, `A ∩ B`, `A ∖ B`,
    `B ∖ A`, `A′`, right the resulting sets `{1, 2, 3, 5}`, `∅`, "Match each operation with its
    result."); `logic_truth_tables` → match (`expression` the row order
    `(p, q) = (T, T), (T, F), (F, T), (F, F)`; left statements `p ∧ q`, `p → q`, `¬(p ∨ q)`, …,
    right their truth-table columns in that row order `T, F, F, F`, "Match each statement with
    its truth-table column (rows in the order shown)."); `matrix_operations` → match
    (`expression` `A = [[…]], B = [[…]]`; left entries `(A + B)₁₁`, `(A − B)₂₁`, `(2A)₁₂`, right
    whole numbers, "Match each entry with its value."); `matrix_multiplication` → match (left
    entries `(AB)₁₁`, `(AB)₁₂`, `(AB)₂₁`, `(AB)₂₂`, `(BA)₁₁`, right whole numbers, same prompt);
    `determinants_systems` → match (left 2 × 2 matrices `[[3, 1], [2, 4]]`, right their
    determinants `10`, "Match each matrix with its determinant."). All right items different;
    items use the "World 16 notation" (truth values `T`/`F` shown per language, matrices as
    grids).
    Mix in these skills: positions 2 and 6 of a 10-question session are always interactive and
    positions 0, 4 and 8 are interactive 1 time in 4 (about 1 question in 4; never two
    interactive questions in a row; every 10-question session of such a skill has at least
    one). Exams, daily challenges and mistakes sessions take questions at chosen positions, so
    they contain interactive questions whenever such a position is drawn. Session rules apply:
    a question's identity also includes its kind and items (in any order), and a match/order
    answer is only ever "the same answer" as an identical match/order answer of the same kind.
- `POST /api/sessions/{session_id}/answer` `{question_id, answer, question_index?}` →
  `{"correct": true, "correct_answer": "12", "explanation": L10n | null, "diagnosis": Diagnosis | null,
   "answered": 3, "correct_count": 2}`
  Answer is a string: integers, decimals (`.` or `,`), fractions `a/b` (compared by value),
  negatives (`-5` or `−5`), ratios `a:b` (positive whole numbers, compared in lowest terms, so
  `6:4` equals `3:2`). Per `input`:
  - `ratio`: must be `a:b`, else 400 `validation_error` (question not consumed);
  - `decimal`: any number without `/`, else 400;
  - `integer` / `fraction`: any number (by value), else 400;
  - `choice`: must be one of the choices, else 400;
  - `time` (since cycle 26): `h:mm` or `hh:mm` — hours 0–23, a `:`, exactly two minute digits
    00–59, spaces around allowed (`3:05`, `03:05`, `15:05`) — else 400 `validation_error`
    ("answer must be a time like 3:05"; `3.05`, `3:5`, `3:65`, `305` are malformed). Compared on
    the 12-hour clock face: `15:05` and `03:05` are right for `3:05`, `0:10` for `12:10`;
    `correct_answer` is `h:mm` with h 1–12;
  - `point` (since cycle 26): two whole numbers separated by `,` (or `;`), optionally in
    brackets, spaces allowed, `-` or `−` for negatives (`(3, -2)`, `(3,-2)`, `3, -2`, `(3; −2)`)
    — else 400 `validation_error` ("answer must be coordinates like (3, -2)"). Right when both
    coordinates are equal; `correct_answer` is `(x, y)` in ASCII (`(3, -2)`);
  - `matrix` (since cycle 30): see "Matrix answers" above (malformed → 400
    `validation_error`, not consumed); right when every cell has the right value;
  - `match` / `order` / `number_line` (since cycle 21): see "Interactive questions" above
    (malformed → 400 `invalid_answer`).
  Some questions carry a `tolerance` (server-side only, not sent; since cycle 10): then a number
  is correct when `|answer − correct_answer| ≤ tolerance` (exact decimal arithmetic), see
  "Rounding and tolerance" below. Without a tolerance the value must be exact.
  Some questions are flagged `lowest_terms` (server-side only, not sent): then a correct value
  must also be fully reduced — `4/6` is **wrong** for "simplify 8/12" (`2/3` is right), `6:4` is
  wrong for "simplify 12:8", and a decimal is wrong where a fraction in lowest terms is asked.
  Whole numbers count as reduced. `correct_answer` uses ASCII (`-5`, `2/3`, `0.75`, `3:2`).
  Each question can be answered once (second time → 400 `validation_error`).
  Since cycle 31 the body may also carry `question_index` (see "Answer question index").

  `diagnosis` (since cycle 7; the field is always present): for a **wrong** answer, the most
  likely mistake, found by per-skill heuristics that compare the answer with typical errors;
  `null` when the answer is correct or no heuristic fits (the normal `explanation` still applies).
  Decimals in `explanation` and `diagnosis.message` (since cycle 15) follow the language like
  lesson prose: `en` writes `0.75`, `es`/`eu`/`ca`/`gl` write `0,75`, and in a text of those
  four languages that has such a decimal, every `, ` separating two numbers becomes `; `
  (`(2,5; 3)`, `1,5; 2,25; 4`).
  Applied on output, so answers stored before cycle 15 are shown the same way. `prompt`,
  `expression`, `choices` and `correct_answer` keep the practice notation with `.` in every
  language (the checker still accepts `.` and `,`).
  `Diagnosis = {"code": "forgot_carry", "message": L10n}`. `message` says why the answer is wrong
  and how to fix it, with the question's own numbers (e.g. for `47 + 38` answered `75`: "7 + 8 =
  15: write 5 and carry 1 ten. 4 + 3 + 1 = 8 tens, so 47 + 38 = 85, not 75."). It uses the same
  notation as expressions. Codes (open set — clients must tolerate new ones; show `message`):

  | code | mistake |
  |------|---------|
  | `off_by_one` | exactly one more / one less than the answer (counting slip) |
  | `off_by_ten` | ten more / ten less (tens miscounted) |
  | `wrong_direction` | the number before instead of after (or the other way round), or a sequence continued the wrong way |
  | `counted_by_ones` | sequence continued in steps of 1 instead of its real step |
  | `skipped_step` | sequence: one step too far / too short |
  | `sign_reversed` | `<` and `>` swapped |
  | `biggest_smallest_swapped` | picked the smallest number when the biggest was asked (or vice versa) |
  | `ignored_sign` | the sign of a negative number was ignored (comparing −8 > −3, or −7 + 3 worked as 7 + 3) |
  | `place_confused` | the wrong place's digit (tens ↔ ones ↔ hundreds) |
  | `whole_number_not_digit` | the whole number instead of one digit |
  | `wrong_operation` | used the opposite operation (+ ↔ −, × ↔ ÷, × ↔ +) |
  | `forgot_carry` | carry not added (47 + 38 → 75; 47 × 3 → 121) |
  | `carry_written` | ones sum written in full (47 + 38 → 715) |
  | `smaller_from_larger` | subtracted the smaller digit from the larger (52 − 27 → 35) |
  | `forgot_borrow` | borrowed for the ones but the tens did not go down |
  | `digit_transposition` | right digits, swapped order (85 → 58) |
  | `times_off_by_one` | one group too many / too few (7 × 6 answered 49); only when the number of groups is ≤ 12; adding the factors (`wrong_operation`) wins when both fit |
  | `partial_product` | only part of the number multiplied / place value lost (43 × 3 → 21) |
  | `remainder_quotient_swapped` | gave the quotient when the remainder was asked, or vice versa |
  | `remainder_too_big` | remainder ≥ divisor |
  | `fraction_inverted` | numerator and denominator swapped |
  | `shaded_unshaded_swapped` | counted the unshaded parts instead of the shaded ones (or vice versa) |
  | `part_over_part` | shaded parts over unshaded parts instead of over all parts |
  | `added_instead_of_multiplying` | equivalent fractions / ratios / proportions done by adding the difference |
  | `divided_one_term` | only the numerator or only the denominator changed |
  | `not_lowest_terms` | value right but not fully simplified (the separate lowest-terms rule) |
  | `compared_numerators_only` | fractions compared by numerators, ignoring different denominators |
  | `bigger_denominator_bigger` | same numerator: thought a bigger denominator means a bigger fraction |
  | `added_numerators_and_denominators` | 1/2 + 1/3 → 2/5 |
  | `no_common_denominator` | numerators added/subtracted over one of the original denominators |
  | `fraction_bar_as_point` | 3/4 written as 3.4 |
  | `decimal_place` | right digits, decimal point in the wrong place (× or ÷ 10) |
  | `wrong_power_of_ten` | 0.25 → 25/10 (wrong denominator 10/100/1000) |
  | `percent_as_number` | the percentage used as a plain number (25% of 80 → 80 − 25) |
  | `complement` | the other part (100% − p%) instead of p% |
  | `only_the_change` | gave the discount/increase instead of the final price |
  | `wrong_base` | percentage change computed on the new price instead of the original (also matched when rounded or cut to a whole number) |
  | `ratio_reversed` | a:b written as b:a |
  | `divided_wrong_way` | rule of three upside down (total × a ÷ b) |
  | `wrong_sign` | right size, wrong sign (sign rules) |
  | `subtracting_negative` | a − (−b) treated as a − b |
  | `left_to_right` | worked strictly left to right instead of the order of operations (the message lists the correct steps in order) |
  | `ignored_brackets` | brackets not done first (the message lists the correct steps in order) |
  | `multiplied_base_exponent` | 2^3 → 6 |
  | `power_zero_or_one` | n^0 ≠ 1 or n^1 ≠ n confusion |
  | `exponent_off_by_one` | multiplied the base one time too many / too few |
  | `halved_instead_of_root` | √36 → 18 |
  | `juxtaposed_digits` | (since cycle 10) `2x` with x = 3 read as 23 instead of 2 × 3 |
  | `squared_negative` | (since cycle 10) the square of a negative number taken as negative ((−3)^2 → −9) |
  | `combined_unlike_terms` | (since cycle 10) x terms and number terms added together (3x + 4 → 7x) |
  | `moved_without_sign_change` | (since cycle 10) a term moved to the other side of the equation without changing its sign/operation (x + 7 = 12 → x = 19) |
  | `divided_one_side` | (since cycle 10) only one side of the equation divided (2x + 3 = 11 → 2x = 8 → x = 8) |
  | `perimeter_area_confused` | (since cycle 10) gave the area when the perimeter was asked, or vice versa |
  | `two_sides_only` | (since cycle 10) perimeter of a rectangle: only one length and one width added |
  | `missing_sides` | (since cycle 10) L-shape perimeter: only the labelled sides added (the two unlabelled ones forgotten) |
  | `unit_confusion` | (since cycle 10) mixed units (m and cm) not converted to the same unit |
  | `forgot_to_halve` | (since cycle 10) triangle area: base × height not divided by 2 |
  | `used_slant_side` | (since cycle 10) triangle area: a slanted side used instead of the height |
  | `forgot_cut_out` | (since cycle 10) L-shape area: the cut-out corner not subtracted |
  | `diameter_for_radius` | (since cycle 10) circle: the diameter used as if it were the radius |
  | `radius_for_diameter` | (since cycle 10) circle: the radius used where the diameter was needed (C = π × r) |
  | `area_circumference_confused` | (since cycle 10) circle: area and circumference formulas swapped (also r² done as r × 2) |
  | `forgot_pi` | (since cycle 10) circle: π left out (A = r²) |
  | `wrong_angle_total` | (since cycle 10) used 360° where the angles add up to 180° (or the other way round) |
  | `opposite_adjacent_confused` | (since cycle 10) vertically opposite angles are equal, neighbours on a line add up to 180°: mixed up |
  | `added_legs` | (since cycle 10) Pythagoras: the two sides added instead of squared, added and square-rooted |
  | `forgot_square_root` | (since cycle 10) Pythagoras: a² + b² (or c² − a²) given without the square root |
  | `added_squares_for_leg` | (since cycle 10) Pythagoras: a shorter side found with c² + a² instead of c² − a² |
  | `forgot_dimension` | (since cycle 10) volume: only two of the three dimensions multiplied |
  | `sum_product_confused` | (since cycle 13) expanding (x + a)(x + b): the product a·b used for the x-coefficient (or the sum a + b for the number term) |
  | `forgot_middle_term` | (since cycle 13) (x + a)^2 expanded as x^2 + a^2: the middle term 2ax forgotten |
  | `forgot_negative_root` | (since cycle 13) x^2 = k: only the positive square root taken (there are two solutions, ±√k) |
  | `root_sign_flipped` | (since cycle 13) (x − a)(x + b) = 0 solved as x = −a / x = b: the solutions read with the wrong sign from the factors |
  | `rise_run_swapped` | (since cycle 13) slope computed as change in x ÷ change in y (run over rise) |
  | `slope_intercept_confused` | (since cycle 13) gave the slope m when the intercept b was asked, or the other way round |
  | `intercept_sign_error` | (since cycle 13) b = y + m·x instead of b = y − m·x (line through a point; tangent line) |
  | `composition_order` | (since cycle 13) f(g(a)) worked as g(f(a)) (inner and outer function swapped) |
  | `solved_for_other_variable` | (since cycle 13) simultaneous equations: gave y when x was asked, or the other way round |
  | `sin_cos_swapped` | (since cycle 13) sine and cosine mixed up (adjacent/hypotenuse for sin, the other acute angle 90° − θ, the cos value of a special angle, …) |
  | `wrong_trig_ratio` | (since cycle 13) a wrong ratio used (e.g. tan as opposite/hypotenuse, sin with tan's sides) |
  | `degrees_radians_confused` | (since cycle 13) the calculator was in radians (or the angle given in radians) instead of degrees |
  | `multiply_divide_swapped` | (since cycle 13) SOHCAHTOA rearranged wrongly: side × ratio instead of side ÷ ratio, or the other way round |
  | `cosine_rule_sign` | (since cycle 13) cosine rule with + 2bc·cos A instead of − 2bc·cos A |
  | `sine_rule_inverted` | (since cycle 13) sine rule ratio turned upside down (a = b·sin B ÷ sin A) |
  | `zero_over_zero` | (since cycle 13) limit: substituting gives 0/0, which was taken as 0 — factorise and cancel first |
  | `exponent_not_reduced` | (since cycle 13) power rule: the exponent was not lowered by 1 (x^n → n·x^n) |
  | `forgot_power_factor` | (since cycle 13) power rule: the old exponent was not multiplied in front (x^n → x^(n−1); 2ax + b = 0 solved as x = −b/a) |
  | `constant_not_dropped` | (since cycle 13) the derivative of a constant term was kept instead of 0 |
  | `function_not_derivative` | (since cycle 13) gave the value of f(a) instead of the derivative/slope f′(a) |
  | `max_min_swapped` | (since cycle 13) gave the x of the maximum when the minimum was asked, or the other way round |
  | `forgot_lower_limit` | (since cycle 13) definite integral: F(b) given without subtracting F(a) |
  | `limits_swapped` | (since cycle 13) definite integral: F(a) − F(b) instead of F(b) − F(a) |
  | `antiderivative_not_divided` | (since cycle 13) integrating x^n as x^(n+1) without dividing by n + 1 |
  | `differentiated_instead` | (since cycle 13) the integrand was differentiated instead of integrated |
  | `median_not_sorted` | (since cycle 24) median: the middle value(s) of the list as written, without sorting it first |
  | `mean_wrong_count` | (since cycle 24) mean: the total divided by one more or one less than the number of values |
  | `mode_median_confused` | (since cycle 24) gave the median (or the mean) when the mode was asked, or the mode when the median/mean was asked |
  | `range_is_max` | (since cycle 24) range: gave the largest value instead of largest − smallest |
  | `probability_as_count` | (since cycle 24) probability: gave the number of favourable outcomes instead of the fraction favourable ÷ total |
  | `added_not_multiplied` | (since cycle 24) independent events: the probabilities (or the numbers of outcomes) were added instead of multiplied |
  | `replacement_ignored` | (since cycle 24) without replacement worked as with replacement (the second draw still out of all counters), or the other way round |
  | `used_angle` | (since cycle 24) pie chart: the sector's angle in degrees given instead of the count or percentage |
  | `counted_coins` | (since cycle 26) money: gave the number of coins/notes instead of their value |
  | `cents_not_carried` | (since cycle 26) money: the cents made more than 100 but the extra euro was not carried (1.25 € + 0.80 € → 1.05 instead of 2.05) |
  | `hour_hand_rounded` | (since cycle 26) clock: the hour read from the number the short hand is nearest to, not the one it has passed (3:50 read as 4:50) |
  | `clock_hands_swapped` | (since cycle 26) clock: the short (hour) and long (minute) hands mixed up |
  | `hour_not_changed` | (since cycle 26) time: the minutes went past 60 (or below 0) but the hour was not moved on (back) |
  | `time_as_decimal` | (since cycle 26) times or hours worked as decimal numbers (100 minutes in an hour: 4:10 − 2:45 → 165 min; 1.5 h → 150 min) |
  | `wrong_conversion_factor` | (since cycle 26) units: converted with the wrong factor (10, 100 or 1000; 100 minutes in an hour) |
  | `converted_wrong_way` | (since cycle 26) units: multiplied instead of dividing by the factor (or the other way round) |
  | `reflected_wrong_axis` | (since cycle 26) reflection: reflected in the other axis / line (the wrong coordinate changed) |
  | `translated_wrong_way` | (since cycle 26) translation: moved the wrong way (left/right or up/down swapped, or the two moves applied to the wrong coordinates) |
  | `rotated_wrong_way` | (since cycle 26) rotation: 90° turned the other way (clockwise ↔ anticlockwise) |
  | `coordinates_swapped` | (since cycle 26) coordinates written as (y, x) |
  | `geometric_as_arithmetic` | (since cycle 26) geometric sequence continued by adding the first difference instead of multiplying |
  | `first_term_as_coefficient` | (since cycle 26) n-th term: the first term used as the number before n (5, 8, 11 → 5n + 3 instead of 3n + 2) |
  | `midpoint_not_halved` | (since cycle 27) midpoint: the coordinates added but not divided by 2 |
  | `midpoint_half_difference` | (since cycle 27) midpoint: half the difference of the coordinates instead of half the sum |
  | `endpoint_as_midpoint` | (since cycle 27) missing endpoint: M itself given, or the midpoint of the two given points worked out, instead of going on past M by the same step |
  | `endpoint_half_step` | (since cycle 27) missing endpoint: only half the step from A to M added to M |
  | `perpendicular_not_reciprocal` | (since cycle 27) perpendicular slope: only the sign changed (−m instead of −1/m) |
  | `perpendicular_not_negated` | (since cycle 27) perpendicular slope: only turned upside down (1/m instead of −1/m) |
  | `parallel_perpendicular_confused` | (since cycle 27) gave the perpendicular slope when the parallel one was asked, or the other way round |
  | `centre_sign_flipped` | (since cycle 27) circle: the centre read with the signs of the brackets ((x − 2) → −2) |
  | `radius_squared` | (since cycle 27) circle: gave r^2 (the number on the right) instead of its square root |
  | `vector_reversed` | (since cycle 27) vector: subtracted the wrong way round (A − B instead of B − A, or v − u instead of u − v) |
  | `dot_cross_multiplied` | (since cycle 27) dot product: multiplied x by y crosswise (x₁·y₂ + y₁·x₂) instead of x₁·x₂ + y₁·y₂ |
  | `exponents_multiplied` | (since cycle 28) a^m × a^n: the exponents multiplied instead of added (2^3 × 2^4 → 2^12) |
  | `exponents_divided` | (since cycle 28) a^m ÷ a^n: the exponents divided instead of subtracted (5^8 ÷ 5^2 → 5^4) |
  | `power_exponents_added` | (since cycle 28) (a^m)^n: the exponents added instead of multiplied ((3^2)^3 → 3^5) |
  | `negative_exponent_negated` | (since cycle 28) a negative exponent read as a negative number (2^(−3) → −8 instead of 1/8) |
  | `fraction_exponent_multiplied` | (since cycle 28) a fractional exponent multiplied by the base (27^(1/3) → 27 × 1/3 = 9 instead of the cube root 3) |
  | `log_as_quotient` | (since cycle 28) log_b x worked out as x ÷ b (log₂ 8 → 4) |
  | `log_base_argument_swapped` | (since cycle 28) base and argument of the logarithm swapped (log₉ 3 → 2 instead of 1/2; the choice `ln 2 ÷ ln 7` or `log₇ 3`) |
  | `log_product_added` | (since cycle 28) product rule: the arguments added instead of multiplied (log₂ 4 + log₂ 8 = log₂ 12) |
  | `log_quotient_subtracted` | (since cycle 28) quotient rule: the arguments subtracted instead of divided (log₂ 40 − log₂ 5 = log₂ 35) |
  | `exponent_equation_divided` | (since cycle 28) b^x = c solved as x = c ÷ b (2^x = 32 → 16; the choice `7/3` for 3^x = 7) |
  | `base_not_rewritten` | (since cycle 28) only one side rewritten with the common base (4^x = 8 → x = 3 from 8 = 2^3, but 4 = 2^2 was forgotten) |
  | `log_equation_multiplied` | (since cycle 28) log_b x = k solved as x = b × k instead of b^k (log₂ x = 5 → 10) |
  | `linear_instead_of_exponential` | (since cycle 28) growth/decay worked as start × factor × t instead of start × factor^t |
  | `simple_instead_of_compound` | (since cycle 28) percentage growth/decay added t times on the start amount (simple interest) instead of compounding |
  | `factor_as_rate` | (since cycle 28) the growth factor given as the percentage (1.08 → 108% or 1.08 instead of 8%; 0.85 → 85% instead of 15%) |
  | `sum_not_halved` | (since cycle 28) arithmetic series: n × (first + last) without dividing by 2 |
  | `nth_term_as_sum` | (since cycle 28) gave the n-th term instead of the sum of the first n terms |
  | `terms_miscounted` | (since cycle 28) written-out arithmetic sum: one term too few counted ((last − first) ÷ d terms instead of that + 1) |
  | `infinite_sum_plus_r` | (since cycle 28) sum to infinity: a ÷ (1 + r) instead of a ÷ (1 − r) |
  | `derivatives_multiplied` | (since cycle 29) product rule: u′·v′ (the product of the derivatives) instead of u′·v + u·v′ |
  | `product_rule_term_missing` | (since cycle 29) product rule: only one of the two terms (u′·v or u·v′) |
  | `quotient_numerator_reversed` | (since cycle 29) quotient rule: u·v′ − u′·v on top (the sign of the answer flipped) |
  | `product_rule_subtracted` | (since cycle 29) product rule: u′·v − u·v′ (the two terms subtracted instead of added) |
  | `quotient_numerator_added` | (since cycle 29) quotient rule: u′·v + u·v′ on top instead of u′·v − u·v′ |
  | `root_derived_like_log` | (since cycle 29) derivative of √u taken as u′ ÷ u (the rule for ln u) |
  | `denominator_not_squared` | (since cycle 29) quotient rule: divided by v instead of v^2 |
  | `derivatives_divided` | (since cycle 29) quotient rule: u′ ÷ v′ (the quotient of the derivatives) |
  | `chain_inner_missing` | (since cycle 29) chain rule: the derivative of the inside not multiplied in ((3x + 1)^4 → 4(3x + 1)^3; e^(3x) → e^(3x); ln(2x + 1) → 1/(2x + 1)) |
  | `root_half_missing` | (since cycle 29) derivative of √u without the 1/2 (u′ ÷ √u instead of u′ ÷ (2√u)) |
  | `power_rule_on_exponential` | (since cycle 29) e^(kx) differentiated like a power: the exponent lowered by 1 (k·e^(kx − 1)) |
  | `integrated_instead` | (since cycle 29) the function was integrated instead of differentiated (e^(3x) → e^(3x)/3) |
  | `infeasible_root` | (since cycle 29) optimisation: the other solution of f′(x) = 0, outside the domain (an impossible box) |
  | `optimum_x_value_confused` | (since cycle 29) optimisation: gave the x of the optimum when the optimal value was asked, or the other way round |
  | `wall_side_fenced` | (since cycle 29) fence against a wall: fenced all four sides (a square of side L ÷ 4) |
  | `signed_area_net` | (since cycle 29) area: one integral over the whole interval although the curve crosses the axis (the parts below cancel the parts above) |
  | `negative_area` | (since cycle 29) area given as a negative number (the integral of a curve below the axis, or the curves subtracted the wrong way round) |
  | `only_one_curve` | (since cycle 29) area between two curves: integrated only one of them (the line or the parabola; its integral, its size or its area to the x-axis) instead of the difference |
  | `constant_of_integration_missing` | (since cycle 29) differential equation: the + C was left out (C = 0) instead of found from the starting value |
  | `initial_value_as_constant` | (since cycle 29) differential equation: C taken as the starting value y₀ although x₀ ≠ 0 |
  | `exponent_coefficient_swapped` | (since cycle 29) dy/dx = ky, y(0) = a: y = k·e^(ax) instead of a·e^(kx) |
  | `union_intersection_swapped` | (since cycle 30) sets: the union worked out as the intersection, or the other way round |
  | `difference_reversed` | (since cycle 30) sets: B ∖ A instead of A ∖ B |
  | `complement_not_taken` | (since cycle 30) sets: the set itself instead of its complement (A for A′, A ∪ B for (A ∪ B)′) |
  | `overlap_double_counted` | (since cycle 30) inclusion–exclusion: the overlaps not subtracted (n(A) + n(B) for n(A ∪ B); the sum of the single sets for three) |
  | `triple_overlap_missed` | (since cycle 30) three sets: n(A ∩ B ∩ C) not added back |
  | `neither_confused` | (since cycle 30) gave the number in A ∪ B (inside the circles) when the number outside was asked, or the other way round |
  | `region_not_subtracted` | (since cycle 30) Venn region: a total given for the asked region without subtracting the other regions inside it (n(A) for only A; one region of A forgotten) |
  | `implication_false_antecedent` | (since cycle 30) logic: p → q taken as false when p is false (worked out like p ∧ q) |
  | `or_as_exclusive` | (since cycle 30) logic: p ∨ q taken as false when both are true (exclusive or) |
  | `negation_ignored` | (since cycle 30) logic: the ¬ signs were left out |
  | `biconditional_as_implication` | (since cycle 30) logic: p ↔ q worked out like p → q |
  | `de_morgan_not_flipped` | (since cycle 30) De Morgan: the negation moved inside without changing ∧ into ∨ (or ∨ into ∧) |
  | `converse_confused` | (since cycle 30) q → p (the converse) taken as equivalent to p → q |
  | `inverse_confused` | (since cycle 30) ¬p → ¬q (the inverse) taken as equivalent to p → q |
  | `subtraction_reversed` | (since cycle 30) matrices: B − A instead of A − B |
  | `scalar_added` | (since cycle 30) matrices: kA worked out by adding k to every entry |
  | `entry_indices_swapped` | (since cycle 30) matrices: the entry in row j, column i given for row i, column j (row and column swapped) |
  | `transpose_index_kept` | (since cycle 30) transpose: the entry (or matrix) of A itself instead of Aᵀ |
  | `scalar_missed` | (since cycle 30) matrices: one of the numbers in front (2A − 3B) not multiplied in |
  | `entrywise_product` | (since cycle 30) product: entries multiplied position by position instead of row × column |
  | `factors_commuted` | (since cycle 30) product: BA worked out instead of AB (matrix products do not commute) |
  | `row_times_row` | (since cycle 30) product: a row of A times a row of B instead of a column of B |
  | `product_size_inner` | (since cycle 30) size of a product: the inner sizes taken (3 × 3 for 2 × 3 by 3 × 2) instead of the outer ones |
  | `product_defined_confused` | (since cycle 30) size of a product: "not defined" although the columns of A match the rows of B, or a size although they do not |
  | `det_diagonals_added` | (since cycle 30) determinant: ad + bc instead of ad − bc |
  | `det_sign_reversed` | (since cycle 30) determinant: bc − ad (the sign flipped; also a 3 × 3 expanded with the opposite sign) |
  | `cofactor_signs_ignored` | (since cycle 30) 3 × 3 determinant: every cofactor added (the +, −, + signs left out) |
  | `inverse_not_divided` | (since cycle 30) inverse: the swapped/negated matrix not divided by the determinant |
  | `inverse_swap_missing` | (since cycle 30) inverse: a and d not swapped |
  | `inverse_signs_missing` | (since cycle 30) inverse: b and c not negated |
  | `cramer_unknowns_swapped` | (since cycle 30) system: the value of the other unknown (y for x) |
  | `cramer_inverted` | (since cycle 30) Cramer's rule: D ÷ Dx instead of Dx ÷ D |
  | `subtracted_one_angle` | (since cycle 37) triangle angles: only one of the known angles subtracted from 180° (also: the right angle or the second base angle of an isosceles triangle forgotten) |
  | `known_angles_added` | (since cycle 37) triangle angles: the two known angles added, not subtracted from 180° |
  | `isosceles_apex_base_confused` | (since cycle 37) isosceles triangle: the angle between the equal sides taken as a base angle, or a base angle as that angle |
  | `interior_for_exterior` | (since cycle 37) the interior angle at B given instead of the exterior angle ∠CBD |
  | `angle_instead_of_x` | (since cycle 37) angles with x: the size of an angle (2x, x + 20, …) given instead of x |
  | `angle_sum_check` | (since cycle 37) true/false "can a triangle have these angles?": answered without checking that they add up to exactly 180° |
  | `stopped_early` | (since cycle 45) word problems: the result of a middle step given as the answer |
  | `extra_number_used` | (since cycle 45) word problems: used the number of the story that is not needed |
  | `other_part` | (since cycle 45) word problems: the other amount (what was eaten instead of what is left, the discount instead of the price) |
  | `doubled_sum_given` | (since cycle 46) three equations added: 2(x + y + z) given instead of x + y + z |
  | `equations_subtracted` | (since cycle 46) elimination: the equations subtracted when they had to be added |
  | `right_side_missed` | (since cycle 46) elimination: the left sides added, the right-hand sides not |
  | `ruffini_root_sign` | (since cycle 46) Ruffini with −a on the left (−2 to divide by x − 2) |
  | `ruffini_subtracted` | (since cycle 46) Ruffini's table: the columns subtracted instead of added |
  | `quotient_degree_kept` | (since cycle 46) quotient (or the equation left) written one degree too high |
  | `not_a_root` | (since cycle 46) "which number is a root?": P is not 0 there |
  | `zero_root_missed` | (since cycle 46) the solution x = 0 forgotten (divided by x) |
  | `degree_as_count` | (since cycle 46) the degree taken as the number of real solutions; two points for every line and parabola |
  | `negative_square_counted` | (since cycle 46) biquadratic: a negative t counted as if it gave solutions |
  | `t_instead_of_x` | (since cycle 46) biquadratic: a value of t given instead of x |
  | `x_instead_of_t` | (since cycle 46) biquadratic: a value of x given when t is asked |
  | `substitution_wrong_power` | (since cycle 46) biquadratic: x⁴ not turned into t², or x² into t² |
  | `numerator_for_denominator` | (since cycle 46) excluded value: the zero of the numerator |
  | `one_denominator_only` | (since cycle 46) excluded values or common denominator from one fraction only |
  | `denominators_added` | (since cycle 46) common denominator: the sum of the denominators |
  | `excluded_value_kept` | (since cycle 46) rational equation: a solution that makes a denominator 0 |
  | `valid_solution_given` | (since cycle 46) "which value is not a solution?": the one that is |
  | `bracket_not_distributed` | (since cycle 46) rational equation: the number multiplied only x, not the bracket |
  | `inner_value_given` | (since cycle 46) the value of the denominator or of the radicand given instead of x |
  | `false_solution_kept` | (since cycle 46) irrational equation: a false solution given or counted |
  | `forgot_to_square` | (since cycle 46) irrational equation: the other side not squared |
  | `root_not_isolated` | (since cycle 46) irrational equation: squared term by term before leaving the root alone |
  | `condition_ignored` | (since cycle 46) non-linear system: the solution that does not meet the condition (x > y, x > 0) |
  | `domain_denominator` | (since cycle 48) domain of a fraction: the zeros of the denominator, or that it has none |
  | `one_condition_only` | (since cycle 48) domain with a root and a denominator: only one of the two conditions |
  | `domain_end_point` | (since cycle 48) domain: the end point wrongly included or left out |
  | `inequality_reversed` | (since cycle 48) domain: the inequality the wrong way round |
  | `axes_confused` | (since cycle 48) cut with the other axis |
  | `denominator_for_numerator` | (since cycle 48) cut with the x-axis: the zero of the denominator |
  | `infinity_sign` | (since cycle 48) infinite limit with the wrong sign |
  | `side_limit_finite` | (since cycle 48) one-sided limit: a number although the denominator goes to 0 |
  | `degrees_misread` | (since cycle 48) limit at infinity: the degrees compared wrongly |
  | `constant_terms_divided` | (since cycle 48) limit at infinity: the constant terms divided |
  | `hole_as_asymptote` | (since cycle 48) a shared zero of numerator and denominator taken as an asymptote |
  | `asymptotes_swapped` | (since cycle 48) vertical and horizontal asymptotes swapped |
  | `oblique_constant_missed` | (since cycle 48) oblique asymptote without its number (y = x) |
  | `quotient_not_divided` | (since cycle 48) oblique asymptote: divided term by term only |
  | `growth_reversed` | (since cycle 48) growing and falling swapped |
  | `stationary_confused` | (since cycle 48) maximum or minimum where f′ is not 0, or growth where it is |
  | `wrong_interval` | (since cycle 48) an interval that does not match the sign of the derivative |
  | `curvature_reversed` | (since cycle 48) ∪ and ∩ swapped |
  | `no_sign_change` | (since cycle 48) inflection point where f″ is 0 without changing sign |
  | `first_derivative_for_second` | (since cycle 48) the zero of f′ given for the inflection point |
  | `graph_feature_missed` | (since cycle 48) graph and function that do not match (the message compares their features) |
  | `statement_false` | (since cycle 48) a false statement about a graph |
  | `limits_not_crossings` | (since cycle 48) region or integral with other limits than the crossings |
  | `integral_order_reversed` | (since cycle 48) bottom graph minus top graph |
  | `curves_added` | (since cycle 48) the graphs added instead of subtracted |
  | `half_plane_side` | (since cycle 49) the wrong side of the border |
  | `border_forgotten` | (since cycle 49) ≤ or < (solid or dashed): whether the border is included |
  | `border_line_wrong` | (since cycle 49) the border is another line |
  | `border_misplaced` | (since cycle 49) a point taken as on the border when it is not, or the other way round |
  | `solution_given` | (since cycle 49) a point or inequality that is met, when the one that is not was asked |
  | `one_inequality_missed` | (since cycle 49) a point that misses one of the inequalities, or is on only one of the two borders |
  | `vertex_not_checked` | (since cycle 49) a crossing of borders outside the region |
  | `not_a_vertex` | (since cycle 49) a point of the region that is no corner |
  | `not_best_vertex` | (since cycle 49) a vertex, or its value, that is not the best |
  | `constraint_reversed` | (since cycle 49) “at most” and “at least” mixed up |
  | `coefficients_swapped` | (since cycle 49) the numbers of x and y exchanged |
  | `coefficients_ignored` | (since cycle 49) x + y instead of ax + by |
  Also used by world 17 (since cycle 46): `wrong_sign`, `solved_for_other_variable`,
  `biggest_smallest_swapped`, `root_sign_flipped`, `forgot_negative_root`, `forgot_middle_term`,
  `forgot_square_root`, `moved_without_sign_change`, `added_instead_of_multiplying`.
  Also used by world 18 (since cycle 48): `wrong_sign`, `numerator_for_denominator`, `fraction_inverted`,
  `max_min_swapped`, `optimum_x_value_confused`, `function_not_derivative`, `signed_area_net`,
  `negative_area`, `only_one_curve`.
  Also used by linear programming (since cycle 49): `coordinates_swapped`, `max_min_swapped`, `axes_confused`,
  `divided_one_side`, `divided_one_term`, `wrong_sign`, `wrong_operation`.
  Also used by the word problems (since cycle 45): `wrong_operation`, `off_by_one`, `off_by_ten`,
  `percent_as_number`, `wrong_base`, `added_instead_of_multiplying`,
  `added_numerators_and_denominators`, `unit_confusion`, `perimeter_area_confused`,
  `forgot_dimension`, `wrong_angle_total`, `added_legs`, `radius_for_diameter`,
  `area_circumference_confused`, `forgot_pi`.
  Also used by `triangle_angle_sum` (since cycle 37): `wrong_angle_total` (360° instead of 180°),
  `forgot_to_halve` (isosceles: 180° − apex not halved), `off_by_ten`.

  Existing codes also used in worlds 7–8: `wrong_operation` (e.g. 3x = 21 → 21 − 3; rectangle
  area 8 + 5; volume 6 + 4 + 3), `ignored_brackets` (3(x + 2) worked as 3x + 2), `ignored_sign`
  (a negative x used as positive), `wrong_sign` (the solution with the wrong sign),
  `fraction_inverted` (4x = 6 → x = 4/6), `multiplied_base_exponent` (x^2 → 2x; a cube's
  side × 3 instead of side³), `off_by_ten` (an arithmetic slip of 10, e.g. 180 − 130 = 60).
  Existing codes also used in worlds 9–11 (since cycle 13): `wrong_sign` (a solution, slope or
  value with the wrong sign), `biggest_smallest_swapped` (the smaller solution of a quadratic
  given when the larger was asked, or vice versa), `squared_negative` (f(−2) with x^2 taken as
  −4), `ignored_sign` (f(−3) worked out as f(3)), `fraction_inverted` (a trigonometric
  ratio upside down, `tan 30° = √3` for `√3/3`), `forgot_square_root` (cosine rule: a² given
  instead of a).
  Existing codes also used in world 12 (since cycle 24): `not_lowest_terms` (a probability or a
  pie-chart fraction not simplified), `part_over_part` (favourable ÷ unfavourable instead of ÷
  total), `fraction_inverted` (total ÷ favourable), `wrong_operation` (a chart difference added
  instead of subtracted), `complement` (the probability of the event *not* happening).
  Existing codes also used by the cycle 26 skills: `wrong_operation` (change added instead of
  subtracted; a time added instead of subtracted), `forgot_borrow` (5.00 − 3.65 → 2.35),
  `skipped_step` (a sequence term one step too far/short; the (n−1)th or (n+1)th term),
  `wrong_direction` (a sequence continued the wrong way), `juxtaposed_digits` (`3n` with n = 10
  read as 310).
  Existing codes also used in world 13 (since cycle 27): `added_legs` (a length as |Δx| + |Δy|),
  `forgot_square_root` (Δx² + Δy² without the square root), `coordinates_swapped` (a point or
  vector written as (y, x)), `rise_run_swapped` (slope as Δx ÷ Δy), `wrong_sign` (a slope with
  the wrong sign), `intercept_sign_error` (b = y + m·x).
  Existing codes also used in world 14 (since cycle 28): `fraction_inverted` (a negative power
  given as its reciprocal: 2^(−3) → 8), `wrong_sign` (the logarithm of a fraction with the wrong
  sign: log₂ (1/8) → 3), `multiplied_base_exponent` (base × exponent: 27^(2/3) → 18),
  `moved_without_sign_change` (a shift kept its sign: 2^(x + 1) = 16 → x = 5;
  log₂ (x − 1) = 3 → x = 7).
  Existing codes also used in world 15 (since cycle 29): `function_not_derivative` (f(a) instead
  of f′(a)), `exponent_not_reduced` ((3x + 1)^4 → 12(3x + 1)^4), `forgot_power_factor` (the
  old exponent not brought down: (2x − 5)^3 → 2(2x − 5)^2), `fraction_inverted`
  (ln(2x + 1) → (2x + 1)/2), `max_min_swapped` (the other stationary point of a cubic),
  `antiderivative_not_divided` (x^n integrated as x^(n + 1)), `forgot_lower_limit` (F(b)
  without − F(a)), `differentiated_instead` (the integrand / right-hand side differentiated
  instead of integrated), `linear_instead_of_exponential` (dy/dx = ky solved as y = a + kx).
  Since cycle 30 (carry-over): `denominator_not_squared` also fires when v(a) = −1 (dividing by
  v instead of v^2 then gives −f′(a), the same number as a reversed numerator; the squaring is
  reported, and the message also names the order of the top) and when both slips are made
  (top reversed and not squared: (u·v′ − u′·v) ÷ v); `only_one_curve` also fires when a
  parabola's own roots are not whole numbers or fractions (its area to the axis is then skipped,
  its signed integral and the size of it still count).
- **Figures** (since cycle 10). `Figure` is a small JSON description of a drawing, discriminated by
  `type`. Numbers are drawing sizes in one unit per figure (draw to scale, fit the available
  width); the text to write on the drawing is in `labels`, already formatted and
  language-neutral (`"8 cm"`, `"1.2 m"`, `"x"`): draw a label only when its key is present (an
  edge without a label is drawn plain). The unknown the question asks about is labelled `x`.
  Clients must ignore unknown fields and show nothing (not an error) for an unknown `type`.
  `highlight` (optional, rect/triangle/circle/lshape): `"area"` = fill the inside (area is
  asked), `"perimeter"` = emphasize the outline (perimeter/circumference is asked); absent = plain.
  - `rect` — `{"type":"rect","w":8,"h":5,"equal_sides":false,"highlight":"perimeter",
    "labels":{"w":"8 cm","h":"5 cm"}}`: a w × h rectangle, `w` horizontal. Label keys: `w` (bottom
    edge), `h` (left edge). `equal_sides: true` (a square) → draw equal-side tick marks on all four
    sides (then usually only `w` is labelled). Right angles are implied (no markers needed).
    `wall` (since cycle 30, optional, absent = none): `"top"` | `"bottom"` | `"left"` |
    `"right"` — that side is a wall, not a fence: draw it as a thick hatched line (light and dark
    themes) instead of a plain edge; screen-reader text "one side is a wall". Used by the
    `optimisation` "against a wall" field (`"wall": "top"`; the fenced side parallel to the wall
    is the labelled bottom edge `w`).
  - `triangle` — `{"type":"triangle","points":[[0,0],[8,0],[3,4]],"right_angle":null,
    "height":true,"highlight":"area","labels":{"AB":"8 cm","CA":"5 cm","h":"4 cm"}}`:
    vertices A, B, C in that order, coordinates with the y axis **up**; A = (0,0), AB lies on
    y = 0 (the base, at the bottom), C has y > 0 (coordinates may have 2 decimals). Label keys:
    `AB`, `BC`, `CA` (the sides, written next to their midpoints, outside the triangle) and `h`.
    `right_angle`: `"A"`, `"B"`, `"C"` or `null` = vertex that gets a small right-angle square.
    `height: true` → dashed line from C straight down to AB (foot at (C.x, 0), always on AB),
    with a right-angle square at the foot and label `h` next to it.
    `angles` (since cycle 13, optional, absent = none): angle labels by vertex,
    `{"A": "35°", "C": "x"}` or `{"A": "θ"}` (keys `A`, `B`, `C`; values already formatted) → draw
    a small arc inside the triangle at that vertex and write the text next to it. A vertex in
    `right_angle` never has an `angles` entry. World 10 example (right angle at B, θ at A,
    opposite side BC, adjacent AB, hypotenuse CA):
    `{"type":"triangle","points":[[0,0],[4,0],[4,3]],"right_angle":"B","height":false,
    "labels":{"AB":"4 cm","BC":"3 cm","CA":"5 cm"},"angles":{"A":"θ"}}`. Non-right triangles
    (`sine_cosine_rule`) have `right_angle: null` and no 90° angle; their base angles at A and B are always below
    90° (0 < C.x < B.x), an obtuse angle is always at C.
    Since cycle 37 (`triangle_angle_sum`; optional, additive, absent = off — older clients may
    ignore them): `names: true` → write the vertex letters `A`, `B`, `C` just outside their
    vertices (and `D` at the end of the exterior ray when `exterior` is present);
    `equal_sides: ["BC", "CA"]` (any of `AB`, `BC`, `CA`) → one small tick mark across the middle
    of each listed side (isosceles triangles); `exterior: {"at": "B", "label": "?"}` → extend side
    AB beyond B to a point D (the extension half as long as AB, drawn like a side), mark the angle
    at B between ray BD and side BC (outside the triangle) with an arc and write `label` next to
    it (`at` is always `"B"`; B then has no `angles` entry). Example:
    `{"type":"triangle","points":[[0,0],[10,0],[4.06,5.81]],"right_angle":null,"height":false,
    "labels":{},"angles":{"A":"55°","C":"60°"},"names":true,"exterior":{"at":"B","label":"?"}}`.
    In `triangle_angle_sum` A and B are always acute (0 < C.x < B.x; the largest, obtuse or right
    angle is at C), the drawn angles equal the numbers within 1°, the asked angle is labelled
    `?` (an isosceles "apex given" question labels both base angles `?`), angles written with x
    are labelled with their expression (`x`, `2x`, `x + 20`, `2x − 10`), and a right angle (always
    at C) is shown by `right_angle: "C"` with no `angles` entry.
  - `circle` — `{"type":"circle","r":4,"highlight":"area","labels":{"r":"4 cm"}}`: circle of
    radius `r` with a dot at the centre. Exactly one of the label keys: `r` → draw a radius
    (centre to the right edge) labelled with it; `d` → draw a diameter (left edge to right edge,
    through the centre) labelled with it.
  - `angles` — `{"type":"angles","kind":"straight","known":[130],"unknown":"x"}`: angles in
    degrees; write known angles as `130°` and the unknown as its name (`x`). `kind`:
    - `straight`: a horizontal straight line with rays from a point on it; going
      counter-clockwise from the right half-line: the `known` angles in order, then the unknown
      (last, ending at the left half-line). They add up to 180°.
    - `point`: rays around a point; counter-clockwise from a ray pointing right: the `known`
      angles in order, then the unknown. They add up to 360°.
    - `triangle`: a triangle with base AB horizontal; angle at A (bottom left) = `known[0]`, at B
      (bottom right) = `known[1]`, the unknown at C (top). A known angle of 90 also gets a
      right-angle square. They add up to 180°.
    - `vertical`: two straight lines crossing; one horizontal, the other at `known[0]` degrees
      counter-clockwise from the right half-line. `known[0]` is marked in the sector between the
      right half-line and the upper-right ray; `position` says where the unknown is:
      `"opposite"` = the vertically opposite sector (lower left, equal to `known[0]`),
      `"adjacent"` = the upper-left sector (its neighbour on the horizontal line).
      `position` is only present for `vertical`.
  - `cuboid` — `{"type":"cuboid","l":6,"w":4,"h":3,"labels":{"l":"6 cm","w":"4 cm","h":"3 cm"}}`:
    a box drawn in oblique projection: `l` = front width (horizontal), `h` = height (vertical),
    `w` = depth (the slanted edges). Label keys `l`, `w`, `h` (on a front-bottom, a slanted and a
    front-side edge). A cube has l = w = h (often only `l` is labelled).
  - `lshape` — `{"type":"lshape","w":10,"h":8,"cut_w":4,"cut_h":3,"highlight":"perimeter",
    "labels":{"bottom":"10 cm","left":"8 cm","step_h":"4 cm","step_v":"3 cm"}}`: a w × h rectangle
    with a cut_w × cut_h rectangle removed from its **top-right** corner. Outline, counter-clockwise
    from the bottom-left corner: (0,0) → (w,0) → (w,h−cut_h) → (w−cut_w,h−cut_h) → (w−cut_w,h) →
    (0,h). Edge label keys in that order: `bottom` (length w), `right` (h − cut_h), `step_h`
    (cut_w, the inner horizontal edge), `step_v` (cut_h, the inner vertical edge), `top`
    (w − cut_w), `left` (h).
  - `graph` (since cycle 13) — a coordinate grid with a curve:
    `{"type":"graph","x_range":[-2,6],"y_range":[-2,8],"x_step":1,"y_step":2,
    "poly":[3,-4,1],"points":[{"x":3,"y":0,"label":"(3, 0)"}],"tangent_at":3}`.
    `x_range` = `[x_min, x_max]`, `y_range` = `[y_min, y_max]` (whole numbers; the visible window,
    0 is always inside or on the edge of both, so both axes are visible). `x_step`/`y_step`: tick
    (and grid line) spacing; write the tick numbers on the axes (U+2212 for negatives, `0` once at
    the origin is enough). `poly` (optional, absent = no curve): the coefficients of
    y = poly[0] + poly[1]·x + poly[2]·x² + poly[3]·x³ (ascending powers, 2–4 numbers, may be
    fractional such as 0.6666666666666666): a line when it has 2 entries, a parabola with 3, a
    cubic with 4; draw it across the window, clipped to `y_range`. `points`: dots on the grid
    (exact coordinates, may lie on the curve), each with an optional `label` (already formatted,
    e.g. `"(1, 3)"`; absent = dot only), written next to the dot. `tangent_at` (optional, absent
    = no tangent): draw the tangent line to `poly` at x = `tangent_at` (through (a, poly(a)) with
    slope poly′(a), computed by the client from `poly`), clipped to the window, in a second style
    (e.g. dashed). The y axis points **up**. Draw to scale in both directions only if it fits;
    otherwise x and y may use different scales.
    Since cycle 26 (additive, optional, absent = none; used by `transformations`, where
    `x_step = y_step = 1` and the window is at most 13 × 13 units, drawn to scale with square
    cells):
    `"lines": [{"kind": "vertical", "at": 2, "label": "x = 2"}]` — a straight line across the
    whole window in a distinct style (dashed): `kind: "vertical"` = the line x = `at`,
    `"horizontal"` = the line y = `at` (`at` a whole number, never 0: the axes are already drawn);
    write `label` (already formatted, U+2212 minus: `"y = −1"`) next to it.
    Since cycle 48 also `{"kind": "oblique", "at": 1, "slope": -1, "label": "y = −x + 1"}` = the line
    y = `slope`·x + `at`. With `curves` (one per branch, never joined across a vertical line) the lines are
    asymptotes; unlabelled `points` mark the turning points of a `poly`, and the text alternative then says
    the whole points of the curve, never which way it opens.
    `"borders": [{"from": [-1, 7], "to": [7, -1], "dashed": false}]` (since cycle 49) — the borders of half-planes,
    from edge to edge of the window: solid when the border is included (≤, ≥), dashed when it is not (<, >). `areas`
    then holds the solutions inside the window (fill it with a pattern too, it must be read without colour) and
    `points` the named vertices `A`, `B`… Axis numbers go outside the plot. The text alternative gives two points of
    each border, solid or dashed, and the corners of the shaded part, never the inequality.
    `"polygons": [{"points": [{"x": 1, "y": 1, "label": "A"}, {"x": 4, "y": 1, "label": "B"},
    {"x": 1, "y": 3, "label": "C"}]}]` — a closed outline through the points in order (a
    triangle), each vertex a dot with its `label` written next to it (outside the shape).
    Points labelled with a letter (`"A"`, `"A′"`) are named points. Screen-reader text: the
    window, each point/vertex with its label and coordinates, and each line's label (this is what
    is drawn); never the image of a transformation.
    Since cycle 27 (additive, optional, absent = none; used by world 13, where `x_step = y_step =
    1`, the window at most 21 × 21 units, drawn to scale with square cells):
    `"circles": [{"cx": 2, "cy": -3, "r": 5}]` — a circle with centre (`cx`, `cy`) and radius `r`
    (numbers, drawn to scale, clipped to the window; no label of its own: its centre, when
    shown, is a named point `C` in `points`).
    `"vectors": [{"from": [0, 0], "to": [3, 4], "label": "u"}]` — an arrow from `from` to `to`
    (`[x, y]` numbers), the arrowhead at `to`, `label` (optional, absent = none; e.g. `"u"`,
    `"v"`) written next to the middle of the arrow. Screen-reader text: each circle's centre and
    radius, each arrow's label, start and end (what is drawn); never a computed answer (no sum
    of vectors, length or dot product is drawn).
    Since cycle 28 (additive, optional, absent = none; used by world 14 `growth_decay`):
    `"curves": [{"points": [[0, 300], [0.25, 356.76], [0.5, 424.26], …]}]` — a smooth curve
    through the points in order (a sampled polyline, x increasing, at most 81 points, numbers
    rounded to 2 decimal places, all inside the window), drawn like `poly` (solid, same style).
    It is an exponential curve y = start × factor^x sampled every 0.25 from x = 0. For an
    exact-value question (`N(t) = a × f^t → N(k) = ?`) the curve stops at x = k − 1, strictly
    before the asked time, and `x_range` ends there too (`[0, k − 1]`), so the curve shows the
    trend of the first periods and the asked value can never be read from it: no curve point at
    x ≥ k − 0.5, and the `y_range` top and `y_step` are chosen so that no tick equals the answer
    and the window top does not bracket it closely. The answer value appears in no figure field.
    Lesson figures (no question) draw the full curve over the window, stopped at the top of the
    window if it leaves it. These graphs have `x_step` 1 and `y_range` `[0, Y]` with `y_step` a
    round number (Y ÷ `y_step` ≤ 10); the axes carry numbered, evenly scaled ticks. `points`
    then holds only the start point (0, start), unlabelled.
    Screen-reader text: the window, "a curve rising" / "a curve falling" (compare the first and
    last points), and the drawn `points`; never the y-value of any other point of the curve (in
    particular not at the asked time).
    Since cycle 29 (additive, optional, absent = none; used by world 15 `area_under_curve` and
    its lesson): `"areas": [{"from": 0, "to": 2, "points": [[0, 0], [0, -4], [0.1, -3.99], …,
    [2, 0]]}]` — a shaded region: fill the closed polygon through `points` (in order, last
    joined to first; at most 100 points, numbers rounded to 2 decimal places, all inside the
    window) with a translucent fill (light and dark themes) below the curves and points; no
    outline of its own is needed (the curve and the axis are its edges). `from` < `to` are the
    x-limits of the region (numbers). A region between a curve and the x-axis is drawn as
    one entry per part on one side of the axis (a curve crossing the axis inside the interval
    gives two entries split at the crossing). The curve is `poly`; for two curves the second
    (a straight line) is in `curves`. These graphs have `x_step` 1 and `y_range` `[y_min,
    y_max]` with `y_step` = the larger of `y_max` and `−y_min`, so at most one numbered tick is
    drawn above and one below the x-axis: no grid of countable cells, the area can never be
    read off the figure (it is the answer). Screen-reader text: the window, the curve(s) as
    drawn (as for `poly`), and for each entry "a shaded region from x = 0 to x = 2"; never an
    area value.
  - `clock` (since cycle 26) — an analogue clock: `{"type":"clock","hour":3,"minute":40}`.
    `hour` 1–12, `minute` 0–59. A round 12-hour face with the numbers 1–12 and 60 minute marks
    (the 5-minute marks longer), a short hour hand at `(hour mod 12 + minute/60) × 30°` and a long
    minute hand at `minute × 6°`, both clockwise from 12 (the hour hand moves between the numbers:
    at 3:40 it is two thirds of the way from 3 to 4). **No digital time** is printed anywhere.
    Screen-reader text describes what is drawn, the hand positions in the user's language, e.g.
    "Clock: the long hand points at 8; the short hand is between 3 and 4" (for minutes that are
    not a multiple of 5: "the long hand is 2 small marks after 8"), never a computed time such as
    the answer of "in 25 minutes".
  - `coins` (since cycle 26) — euro coins and notes: `{"type":"coins","items":[500,200,50,20,20,5]}`.
    `items`: 1–10 values in **cents**, sorted largest first, drawn in that order (wrap lines as
    needed): coins `1`, `2`, `5`, `10`, `20`, `50` (cent coins, labelled `1 c` … `50 c`), `100`,
    `200` (`1 €`, `2 €` coins) — circles, bigger for bigger values; notes `500`, `1000`, `2000`,
    `5000` (`5 €`, `10 €`, `20 €`, `50 €`) — rectangles. Each item shows its own value; **the
    total is never printed**. Screen-reader text lists the items (grouped: "1 note of 5 euros,
    1 coin of 2 euros, 2 coins of 20 cents, 1 coin of 5 cents"), never the total.
  - `bar_chart` (since cycle 24) — a bar chart or a pictogram:
    `{"type":"bar_chart","categories":["🍎","🍌","🍇","🍓"],"values":[12,7,9,4],
    "axis_max":14,"axis_step":2}` or, as a pictogram,
    `{"type":"bar_chart","categories":["🐱","🐶","🐰"],"values":[8,5,6],"axis_max":10,
    "axis_step":2,"glyph":"⭐","glyph_value":2}`. `categories` (2–6 emoji) and `values` (whole
    numbers ≥ 0, same length) in drawing order. **Bar chart** (no `glyph`): vertical bars, one per
    category (the category written under its bar), a value axis from 0 to `axis_max` with a tick
    and a grid line every `axis_step` (tick numbers written); every value is on a tick or exactly
    halfway between two ticks. **Never print the values** on or above the bars: reading them
    against the axis is the task. **Pictogram** (`glyph` present, with `glyph_value`): one row per
    category (category first), drawing the glyph once per `glyph_value` (a value that is not a
    multiple ends with exactly half a glyph: draw the left half); show a key "⭐ = 2" (the glyph and
    `glyph_value`); the axis fields are still sent and can be ignored. Text descriptions for screen
    readers give what a sighted player can read off the drawing (categories, axis, key and the drawn
    values, e.g. as a hidden data table), never anything that is not drawn (WCAG 1.1.1 parity).
    **Axis** (since cycle 24b): `axis_max` is always a multiple of `axis_step` and larger than
    every value, with at most 10 steps; the labelled ticks are exactly `0, axis_step,
    2·axis_step, …, axis_max` (write every tick number, none other).
    **`category_names`** (optional, since cycle 24b; on `bar_chart` and `table`): an array of the
    same length and order as `categories`, each a localized object `{"en":"apple","es":"manzana",
    "eu":"sagarra","ca":"poma","gl":"mazá"}` (Catalan with ’). Use it for screen-reader
    descriptions and, optionally, a visible caption under/next to the emoji; the emoji
    `categories` remain the identifiers used in expressions. Absent (older questions) = emoji only.
  - `table` (since cycle 24) — a frequency table: `{"type":"table","categories":["🚲","🚌","🚗"],
    "values":[6,11,4]}`: two columns, the category and its value (frequency), one row per category
    in order; the column headers are the client's own ("Category"/"Frequency" in the user's
    language). The values are printed (reading the table is the task).
  - `venn` (since cycle 30) — a Venn diagram:
    `{"type":"venn","sets":["A","B"],"regions":{"A":"7","AB":"3","B":"?","":"5"},"shaded":[]}`.
    A rectangle (the universal set, labelled `U` in a corner) with 2 or 3 overlapping circles,
    one per entry of `sets` (2–3 one-letter names, labelled next to their circle; for 3 the
    usual arrangement: A top-left, B top-right, C bottom). `regions`: text written inside each
    region, keyed by the names of the circles the region is inside, concatenated in `sets` order:
    for two sets `"A"` (only A), `"B"` (only B), `"AB"` (both), `""` (outside both circles, inside
    the rectangle); for three sets `"A"`, `"B"`, `"C"`, `"AB"`, `"AC"`, `"BC"`, `"ABC"`, `""`. The
    values are already formatted (a count `"7"`, or `"?"` for the region the question asks
    about); an absent key = nothing written there. `shaded` (optional, absent = none): region
    keys to fill (translucent fill, light and dark themes, with a pattern so it does not rely on
    colour alone). The answer is never written in the figure: a region-count question shows
    `"?"` in the asked region, a shaded-region question has no counts. Screen-reader text:
    "Venn diagram of A and B", then each written region by name ("only A: 7", "A and B: 3",
    "only B: question mark", "outside both: 5"; three sets also "A and B only", "all three"),
    then "shaded: only A, A and B" when `shaded` is not empty — what is drawn, never a computed
    value.
  - `graphs` (since cycle 48) — small graphs to choose from: `{"type":"graphs","graphs":[…]}`, two to four
    `graph` objects, named A, B, C, D in order. Draw them two by two, each under its letter and with its own
    text alternative; if one of them is broken draw none (the letters would move).
  - `ruffini` (since cycle 46) — Ruffini's table (synthetic division):
    `{"type":"ruffini","root":3,"rows":[["1","−2","−5","8"],["","3","?",""],["1","1","",""]]}`. `root` =
    the number on the left; three rows of the same length: coefficients, products, sums (the last sum
    is the remainder). `""` = still empty, `"?"` = the asked cell. Draw it as a real table with named
    rows (screen readers), never as a picture.
  - `pie_chart` (since cycle 24) — a pie chart (or a spinner):
    `{"type":"pie_chart","sectors":[{"label":"🚶","angle":90},{"label":"🚌","angle":180,
    "text":"50%"},{"label":"🚗","angle":90,"text":"90°"}],"spinner":false}`. `sectors` (2–8) in
    order, drawn **clockwise from 12 o'clock**; `angle` = the sector's angle in whole degrees (the
    angles add up to 360). `label`: the sector's name (an emoji, or a number `"3"` on spinners),
    written inside or next to the sector; distinguish sectors by label and a pattern/border, not
    colour alone. `text` (optional, absent = nothing): a printed annotation for that sector
    (`"90°"`, `"25%"`, `"12"`) — the sector a question asks about **never** has a `text`, and text
    descriptions must not give the asked sector's angle as a number. `spinner: true` → draw it as
    a spinner (a pointer/arrow in the centre); spinner sectors are often equal, and several
    sectors may share a label (P(label) = their total angle ÷ 360). **`name`** (optional, since
    cycle 24b): the localized name of the sector's emoji label, same shape as `category_names`
    entries (`{"en":"red circle","es":"círculo rojo",…}`); absent on number labels (`"3"`) and on
    older questions. Use it for screen readers and an optional caption.

- **Rounding and tolerance** (since cycle 10). Every answer is exact unless stated here:
  - World 7: exact. Fractions are compared by value and lowest terms are **not** required
    (`3/2`, `6/4` and `1.5` are all right for 4x = 6); `correct_answer` is in lowest terms.
  - `area_circle_circumference`: the prompt says "use π ≈ 3.14 and round to 1 decimal place".
    `correct_answer` = the value with π = 3.14 rounded to 1 decimal (r = 4: 3.14 × 16 = 50.24 →
    `"50.2"`; whole results are written without `.0`: `"314"`). Tolerance =
    max(0.05, |round₁(π·k) − round₁(3.14·k)|), k = r² (area), 2r or d (circumference): the 3.14
    value, its rounding and the calculator-π value rounded to 1 decimal are all accepted
    (r = 4 area: 50.2, 50.24, 50.3 are right; 50.0 or 50.5 are wrong). "In terms of π" questions
    are choices (`16π`), exact.
  - `pythagoras`: integer triples are exact (`"5"`). When the side is not whole the prompt says
    "round to 1 decimal place": `correct_answer` = the exact length rounded to 1 decimal (√52 =
    7.211… → `"7.2"`), tolerance 0.05 (anything that rounds to 7.2 is right: 7.2, 7.21; 7.3 is
    wrong).
  - All other world 8 answers are whole numbers, exact.
  - Worlds 9 and 11: exact (fractions compared by value, lowest terms **not** required;
    `correct_answer` is in lowest terms: `-1/2`, `26/3`, `2/3`).
  - World 10 `trig_ratios_right_triangle`: exact fractions by value (`6/10` = `3/5` = `0.6`).
    `special_angles`: choices (text) or whole degrees, exact.
  - World 12 (since cycle 24): exact. Probabilities and pie-chart fractions must be in lowest
    terms when `input` is `fraction` (`lowest_terms`; `2/4` is wrong for `1/2`, a decimal is wrong
    there too); means/medians are exact decimals (`6.4`; `6,4` accepted), percentages and counts
    whole numbers.
  - World 13 (since cycle 27): exact, except lengths whose prompt says "round to 1 decimal
    place" (`distance_midpoint`, `vector_length_dot`): `correct_answer` = the exact length
    rounded to 1 decimal (√34 = 5.83… → `"5.8"`), tolerance 0.05 (5.8, 5.83 right; 5.9 wrong).
    Slopes are compared by value (`-2/4` = `-1/2` = `-0.5`, lowest terms **not** required;
    `correct_answer` in lowest terms); points coordinate by coordinate.
  - World 14 (since cycle 28): exact, except `growth_decay` amounts whose prompt says "round
    to 1 decimal place": `correct_answer` = the exact amount rounded to 1 decimal (200 × 0.9^5 =
    118.098 → `"118.1"`), tolerance 0.05 (118.1, 118.098 right; 118.2 wrong). Fractions are
    compared by value (`3/2` = `6/4` = `1.5`, lowest terms not required; `correct_answer` in
    lowest terms).
  - World 15 (since cycle 29): exact. Fractions are compared by value (`-7/4` = `-1.75`,
    lowest terms not required; `correct_answer` in lowest terms); expression choices (`3e^(3x)`,
    `y = 5e^(3x)`, `7/(x + 2)^2`) are compared as text (U+2212 and `-` are the same).
  - World 16 (since cycle 30): exact. Counts, entries and determinants are whole numbers;
    fractions (inverse entries, solutions of systems) are compared by value (lowest terms not
    required; `correct_answer` in lowest terms); matrices cell by cell by value; sets,
    statements, sizes and matrix choices are compared as text (U+2212 and `-` are the same).
  - Linear programming (since cycle 49): exact whole numbers, points coordinate by coordinate, choices as text.
  - World 18 (since cycle 48): exact numbers (fractions by value); everything else is compared as text.
  - World 17 (since cycle 46): exact whole numbers; equations, polynomials and sets are compared as text.
  - Cycle 26 skills: exact. Money and measurements are decimals compared by value (`3.5` =
    `3.50`), times on the 12-hour face (see `time` above), points coordinate by coordinate.
  - World 10 `find_side`, `find_angle`, `sine_cosine_rule` (since cycle 13): the prompt says
    "round to 1 decimal place". `correct_answer` = the exact value (lengths in cm, angles in
    degrees, the calculator in degree mode) rounded to 1 decimal place, whole results without
    `.0` (`"5.7"`, `"35.5"`, `"30"`). **Tolerance 0.1**: any number within 0.1 of
    `correct_answer` is right (5.6, 5.7, 5.74, 5.8 for 5.7), so pupils who rounded sin/cos/tan
    to 2–3 decimals on the way are not punished; 5.9 is wrong.

- `POST /api/sessions/{session_id}/finish` →
```json
{"correct_count": 8, "total": 10, "stars": 2, "xp_gained": 80, "total_xp": 200,
 "level": 2, "level_up": false, "streak_days": 3, "unlocked_skill_ids": [5],
 "new_badges": [Badge], "duration_ms": 83500, "new_record": true,
 "weekly_progress": {"week_start": "2026-12-14", "value": 3, "reached": true},
 "weekly_goal_reached_now": true, "shield_earned": true, "weekly_bonus_xp": 30,
 "streak_shields": 1, "shields_spent": 0, "new_cosmetics": ["crown"]}
```
  Since cycle 40: `new_cosmetics` (also for "Fix my mistakes" sessions) — see "Avatar &
  cosmetics".
  Since cycle 36: `weekly_progress`, `weekly_goal_reached_now`, `shield_earned`, `weekly_bonus_xp`,
  `streak_shields`, `shields_spent` (also for "Fix my mistakes" sessions) — see "Weekly goals &
  streak shields". `total_xp`/`level`/`level_up` include a weekly bonus.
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
  `kind` (since cycle 16, always present): `"practice"`, or `"mistakes"` for a "Fix my mistakes"
  session (other rules and the extra `topics_fixed` field: see "Mistakes practice"). The start
  response (`POST /api/skills/{id}/sessions`) and the review also carry `kind` since cycle 16.

- `GET /api/sessions/{session_id}/review` (auth, owner only: another user's session, an unknown
  or a malformed id → 404 `not_found`, exactly like answer/finish) → all questions of the session:
```json
{"session_id": "uuid", "kind": "practice", "skill_id": 8, "finished": true, "total": 10,
 "answered": 10, "correct_count": 8,
 "questions": [{"id": "uuid", "index": 0, "kind": "numeric", "input": "integer",
   "prompt": L10n, "expression": "47 + 38 = ?", "choices": null, "figure": Figure | null,
   "your_answer": "75", "correct_answer": "85", "correct": false,
   "explanation": L10n | null, "diagnosis": Diagnosis | null}]}
```
  Questions in `index` order. `your_answer` is the answer as stored (trimmed), `null` if not
  answered; `correct` is `null` for unanswered questions. `diagnosis` is the same as the answer
  response gave (computed by the same heuristics; `null` for right or unanswered questions —
  questions answered before cycle 7 get one too). While the session is **not finished**,
  unanswered questions have `correct_answer: null` and `explanation: null` (no peeking); after
  `finish` everything is shown. Works for any session of the caller (finished or not).

## Mistakes practice (since cycle 16)
"Fix my mistakes": a practice mode built from the player's **own** recent wrong answers.

**Topics.** A *topic* is one skill plus one diagnosis code (the `Diagnosis.code` of "Practice
sessions"), or the skill with `code: null` for wrong answers no heuristic explains ("other
mistakes on this skill"). Its *occurrences* are the caller's wrong answers of the last
**30 days** (`answered_at ≥ now − 30 days`) whose question is on that skill and whose diagnosis
(computed on the fly by the same heuristics as the review) has that code. Sources:
- practice sessions — both kinds, `practice` and `mistakes` (answers count at once);
- world exams — finished exams only (answers during a running exam are hidden);
- duels — the caller's own answers, once the caller's play is finished;
- daily challenges — finished challenges only.
Only answered questions count (an unanswered question is never a mistake); other players'
answers never count (a duel's shared questions count only through the caller's own answers).
At most the 500 most recent wrong answers are looked at. Topics on skills that are currently
**locked** for the player (e.g. from a failed skip exam) are not listed until the skill unlocks.

**Fixed.** A topic's `fixed_progress` counts the answers, in **mistakes sessions**, to questions
generated *for that topic* that were answered **after its last occurrence** (`last_seen`): it is
the number of correct answers in a row at the end of that sequence (any wrong answer to such a
question resets it to 0). When it reaches **2** (`fixed_target`) the topic is **fixed**: the fix
is recorded for good (it counts for the badge and appears in the session's `topics_fixed`) and the
topic leaves the list. A correct answer to that skill in normal practice, an exam, a duel or a
daily challenge does not count. A topic comes back (with `fixed_progress: 0`) only if the player
gets it wrong again **after** the fix — a new occurrence anywhere, including a mistakes session;
older occurrences never reopen it.

**Order.** Open (not fixed) topics are ordered: topics seen in the last 7 days first; then by
`count` (more occurrences first), then `last_seen` (more recent first), then curriculum order of
the skill, then `code` (`null` last). The first **8** are *the* mistake topics.

`MistakeTopic`:
```json
{"skill_id": 12, "skill_key": "add_within_100", "world_key": "addition_subtraction",
 "skill_title": L10n, "code": "forgot_carry" | null, "label": L10n, "count": 3,
 "last_seen": "RFC3339", "fixed_progress": 1, "fixed_target": 2}
```
`label`: a short localized name of the mistake (≤ ~40 characters, e.g. "Forgot to carry", "Olvidar
llevar"); for `code: null` it is "Other mistakes" (show it with `skill_title`). Every code of the
diagnosis table has a label; unknown codes (newer server) still come with a label.

Endpoints (all auth; `CurrentUser` rules as usual):
- `GET /api/mistakes` →
```json
{"topics": [MistakeTopic], "open_count": 5, "fixed_total": 3, "window_days": 30,
 "max_topics": 8, "session_size": 10, "fixed_target": 2}
```
  `topics`: the open topics in the order above, at most 8 (empty list = nothing to fix: the
  celebration state). `open_count`: all open topics (may exceed 8). `fixed_total`: distinct
  topics (skill + code) the player has ever fixed (the badge counter).
- `POST /api/mistakes/start` (no body) → 200
```json
{"session_id": "uuid", "kind": "mistakes", "skill_id": 12, "total": 10,
 "topics": [MistakeTopic],
 "questions": [{"id": "uuid", "index": 0, "kind": "numeric" | "choice", "input": "integer",
   "prompt": L10n, "expression": "47 + 38 = ?", "choices": null, "figure": Figure | null,
   "skill_id": 12, "topic": {"skill_id": 12, "code": "forgot_carry" | null}}]}
```
  No open topic → 409 `no_mistakes`. Creates a new session of `kind: "mistakes"` with **10 new
  questions** (`total` 10) over the session's topics (= the current top 8, `topics`): question
  `i` belongs to topic `i mod k` (k = number of topics), so they are interleaved and the first
  topics get the extra questions (one topic → 10 questions on it). Every question is **freshly
  generated** by the topic skill's normal generator (same checker, tolerance, figures as
  practice), never a stored question again: a question equal (same expression, figure and
  prompt) to one of the topic's recent wrong questions or to another question of the session is
  regenerated (best effort, up to 40 tries). Difficulty: near the failed one — a generator
  position (0 = easiest … 9 = hardest, as in a 10-question practice session) within ±1 of the
  topic's most recent occurrence's position (clamped to 0–9; the three positions are tried in
  random order). The failed position is: the question's
  index (scaled to 10 questions) in practice sessions and duels; the stored position in mistakes
  sessions; 6 for world exams (they use positions 4–9); for daily challenges the middle of the
  range used for the player's current stars on the skill (0 → 1, 1 → 3, 2 → 5, 3 → 7). When the
  topic has a code, the server prefers questions where **that mistake is possible** (best
  effort: up to 24 fresh candidates at those positions are generated and the first one whose
  own diagnosis candidates include the code wins — for choice questions, one of the wrong
  choices must be diagnosed with it; if none does, e.g. because no near position of that skill
  can show the mistake, the first fresh question is used). Questions carry their
  `skill_id` (for the lesson/Why? of that skill) and their `topic`. Starting again while
  another mistakes session is open is allowed (each start is a new session, like practice). The
  session's top-level `skill_id` is the first topic's skill (for old clients; prefer the
  per-question `skill_id`).
- Then the **normal session endpoints** with the returned `session_id`:
  - `POST /api/sessions/{id}/answer` — same request, validation and response as practice
    (normal checker; `explanation` and `diagnosis` are given, it is learning, not a test),
    plus, only in mistakes sessions:
    `"topic": {"skill_id": 12, "code": "forgot_carry" | null, "fixed_progress": 1,
    "fixed_target": 2, "fixed": false, "just_fixed": false}` — the question's topic after this
    answer (`fixed`: the topic is fixed now; `just_fixed`: this answer fixed it). A wrong answer
    with the topic's own code is a new occurrence (progress back to 0).
  - `GET /api/sessions/{id}/review` — same shape with `"kind": "mistakes"`; each question also
    has `"topic": {"skill_id", "code"}` (only in mistakes sessions).
  - `POST /api/sessions/{id}/finish` — same shape (`kind: "mistakes"`), plus
    `"topics_fixed": [{"skill_id": 12, "skill_key": "add_within_100", "skill_title": L10n,
    "code": "forgot_carry" | null, "label": L10n}]` = topics fixed by answers of this session
    (in fix order; `[]` if none).
- **Rewards** (like practice replays of mastered skills): **2 XP per correct answer**, no 3-star
  bonus; `stars` is always 0, there are no best times (`new_record: false`), no skill progress,
  no unlocks (`unlocked_skill_ids: []`). It **counts for the practice streak** (`streak_days`,
  streak badges) and its XP for the level, the level badges and the leaderboards (as practice
  XP). It does not count for `sessions_played`, the session badges (`first_session`,
  `perfect_session`, `sessions_N`), stars or world badges, `accuracy`, best times, the daily
  challenge's "recently practised" weighting, or the unlock rule.
- **No farming** (same rules as practice): a mistakes session finished with 0 answers gives 0
  XP and no streak day; finishing twice → 400 (`validation_error`); each question can be
  answered once; finish and every mistakes answer lock the user row, a fix is recorded at most
  once per topic occurrence (unique), so concurrent answers/finishes never double count XP,
  streak days or fixes.
- Badge `mistakes_fixed_10` "Bug fixer": 10 distinct topics fixed (see Badges).

## Offline practice (since cycle 41)
While online, the app downloads an **offline pack**: server-issued practice sessions **without
answers**. The player plays them with no connection (no feedback per question), and the results
are **graded by the server when they sync**, with the normal practice rules. Spec:
`docs/cycles/cycle-41.md`; summary for the clients: `docs/cycles/cycle-41-contract.md`.

**Constants** (server-side, returned where useful):

| name | value | meaning |
|------|-------|---------|
| pack validity | 7 days | `expires_at = issued_at + 7 d`; a session must be **finished** by then |
| sync grace | 7 days | results are accepted until `sync_until = expires_at + 7 d` |
| backdating window | 7 days | a result is credited at its `finished_at` only if that is ≤ 7 days before the sync |
| `min_ms_per_answer` | 1000 | the session must last ≥ 1 s per answered question |
| clock skew | 5 min | allowed difference between the device clock and the server clock |
| pack size | ≤ 3 skills × 3 sessions × 10 questions, ≤ ~200 KB of JSON | |
| packs kept | 5 per user | issuing a 6th deletes the oldest (with its unsynced sessions): **sync before fetching a new pack** |

### `POST /api/offline/pack` (auth)
Query: `skill_id` (optional, the player's current skill). No body.
- Rate limit: `RATE_LIMIT_OFFLINE_PACK` (default **30 per 3600 s per user**, every call counts) →
  429 `rate_limited`. Checked first, before anything else.
- `skill_id` given: an unknown or malformed id → 404 `not_found`; a locked skill → 403 `forbidden`.
- **Skills in the pack** (at most 3, curriculum order of discovery):
  1. the current skill: `skill_id`, or by default the **first unlocked skill (curriculum order)
     with fewer than 3 stars**, or the last unlocked skill when every unlocked skill has 3 stars;
  2. then the next **2 unlocked skills after it** in curriculum order; when fewer than 2 exist,
     the unlocked skills just **before** it (nearest first) fill the gap.
  Locked skills are never in a pack.
- Each skill gets up to **3 sessions**; each session is a normal practice session (10 questions,
  difficulty spread, the session rules: no repeats, no two equal answers in a row). Sessions are
  added round by round (1st session of every skill, then the 2nd, then the 3rd) and a session
  that would push the pack's JSON over ~200 KB is left out.
- The questions are **stored server-side** (with their answers) when the pack is issued; grading
  never uses anything else.

→ 200
```json
{"pack_id": "uuid", "issued_at": "RFC3339", "expires_at": "RFC3339", "sync_until": "RFC3339",
 "min_ms_per_answer": 1000,
 "sessions": [{"offline_session_id": "uuid", "skill_id": 8, "total": 10,
   "signature": "64 lowercase hex chars",
   "questions": [{"id": "uuid", "index": 0, "kind": "numeric", "input": "integer",
     "prompt": L10n, "expression": "47 + 38 = ?", "choices": null, "figure": Figure | null}]}]}
```
`questions[]` have exactly the shape of the practice start response (`POST
/api/skills/{id}/sessions`), including the interactive fields (`match`, `order`, `number_line`,
`choice_labels`, `matrix`) — and **never** `answer`, `correct_answer`, `explanation` or a
diagnosis. `sessions` may be `[]` (e.g. nothing unlocked has a generator — not expected).
`signature` is an HMAC-SHA256 (server secret, see below) over the session id, pack id, user,
skill, `expires_at` and the question ids; the client stores it and sends it back unchanged.

### `POST /api/offline/sync` (auth)
```json
{"pack_id": "uuid",
 "results": [{"offline_session_id": "uuid", "signature": "hex from the pack",
   "started_at": "RFC3339", "finished_at": "RFC3339",
   "answers": [{"question_id": "uuid", "answer": "85"}]}]}
```
- One request per pack. `results`: 1–9 entries, no `offline_session_id` twice (else 400
  `validation_error`). `answers`: at most one per question; `answer` is a string (numbers are
  accepted too) exactly like `POST /api/sessions/{id}/answer` sends it (interactive answers in
  their usual text format); an empty string = not answered; unanswered questions may simply be
  left out. A malformed body (missing `pack_id`/`results`/`offline_session_id`/`signature`/
  `started_at`/`finished_at`, non-RFC3339 times, wrong JSON types) → 400 `validation_error` (see
  "Invalid JSON bodies"); an `answer` that is not a string or number → `invalid_answers` for
  that result.
- `pack_id` unknown, malformed, purged, or another user's → **404 `not_found`** for the whole
  request (the client drops the queued results of that pack).
- Otherwise → **200** with one entry per result, in request order. Each result is checked and
  credited in **its own transaction** (with the user row locked), so one bad result never blocks
  the others:
```json
{"results": [{"offline_session_id": "uuid", "status": "credited" | "rejected",
   "error": null | "already_synced" | "unknown_session" | "bad_signature" | "expired"
            | "implausible_timing" | "invalid_answers",
   "session_id": "uuid" | null, "skill_id": 8, "credited_at": "RFC3339" | null,
   "backdated": true, "result": FinishResult | null}]}
```
  - `credited`: `session_id` is a normal, **finished practice session** of the caller: show the
    review with `GET /api/sessions/{session_id}/review` (every answer, right/wrong, the correct
    answers, explanations, diagnoses). `result` has exactly the shape of the practice finish
    response (`POST /api/sessions/{id}/finish`: `kind: "practice"`, `correct_count`, `total`,
    `stars`, `xp_gained`, `total_xp`, `level`, `level_up`, `streak_days`, `unlocked_skill_ids`,
    `new_badges`, `duration_ms`, `new_record`, `weekly_progress`, `weekly_goal_reached_now`,
    `shield_earned`, `weekly_bonus_xp`, `streak_shields`, `shields_spent`, `new_cosmetics`) plus
    `"credited_on": "YYYY-MM-DD"` (the UTC day credited). Summary toast: "You got
    `correct_count`/`total` in <skill> — `stars` stars!".
  - `rejected`: nothing was credited; `result` and `credited_at` are `null`. The client drops the
    result from its queue (retrying gives the same answer), except that it may keep the review link
    for `already_synced`.
  - Error codes, checked in this order:
    1. `unknown_session` — the id is not a session of this pack (or not the caller's);
    2. `bad_signature` — `signature` is not the server's signature of that session (tampered);
    3. `already_synced` — the session was already credited (`session_id` = that practice session,
       so the client can still show its review); **each offline session is credited exactly
       once**, even when two syncs race (the second one gets `already_synced`);
    4. `expired` — the sync comes after `sync_until`, or `finished_at` is after the pack's
       `expires_at`;
    5. `implausible_timing` — `finished_at` < `started_at`; `started_at` more than 5 min before
       `issued_at`; `finished_at` more than 5 min in the future (server clock); or the session
       lasted less than `min_ms_per_answer` × answered questions;
    6. `invalid_answers` — an answer for a question that is not in this session, two answers for
       one question, an answer longer than 64 characters or neither a string nor a number, or more answers than
       questions.
- **Grading**: by the questions stored at issue time, with the same answer checker as online.
  A malformed answer (e.g. letters in a number field, an invalid `match` list) is graded as
  **wrong** (it never rejects the result). Wrong answers get the usual diagnosis in the review
  and feed "Fix my mistakes" like online wrong answers.
- **Rewards**: exactly the normal practice finish (same code path): stars, best stars/score, XP
  (incl. the 3-star replay rule — no extra XP for playing offline), skill unlocks, the streak,
  weekly goal and shields, badges, `new_cosmetics`. If the skill changed meanwhile (e.g. played
  online), the result is still graded normally: a replay is a replay. Exception: offline sessions
  never set a **best time** (`new_record` is always `false`; the duration comes from the device
  clock).
- **When it counts** (`credited_at`, `backdated`): the session is credited **as if it finished at
  `finished_at`** (`backdated: true`) when the timing is plausible (above) and `finished_at` is
  at most 7 days before the sync; otherwise (older) it is credited **at the sync time**
  (`backdated: false`). `finished_at` slightly in the future (within the 5 min skew) is clamped to
  the sync time. The credited time is the session's `finished_at` (review, history, export), the
  XP event time (leaderboards) and the time of the answers ("Fix my mistakes" window).
- **Streak** (UTC days, like online): let D = the UTC date of `credited_at`.
  - D after the last active day → exactly as if the session had been finished online on day D:
    D-1 active → streak + 1; a gap that the held shields can bridge spends them (see "Weekly goals &
    streak shields"); a longer gap restarts it at 1. `last_active_date` becomes D. **So a valid
    offline day counts for the streak**, e.g. played offline yesterday and synced today keeps the
    streak going.
  - D equal to the last active day → no change (the day already counted).
  - D before the last active day (the player already played online later) → the streak is left
    unchanged (history is not rewritten); XP, stars and the week of D are still credited.
  - `streak_days` in the result is the streak as seen **now** (like `User.streak_days`).
- **Weekly goal**: the session counts for the **week of D** (sessions, and stars risen), so a
  backdated session can complete last week's goal (bonus XP and shield, once per week, as usual).
  `weekly_progress` in the result is that week's progress; its `week_start` may be an earlier
  week than the current one. A past week keeps the goal it had.
- Empty results (0 answers) are credited like an empty online session: `stars` 0, `xp_gained` 0,
  nothing counts.

### Signing secret
`OFFLINE_PACK_SECRET` (env, optional): the HMAC key, at least 32 characters. Unset/empty → a key
derived from `DATABASE_URL` (SHA-256 with a fixed label; stable across restarts and as secret as
the database password, fine for development). Set → it is used as is; shorter than 32
characters → the API refuses to start. Changing it invalidates the signatures of packs already
issued (their results are rejected with `bad_signature`).

### Data
Packs, their sessions and questions are stored per user (`offline_packs`, `offline_sessions`,
`offline_questions`, migration 0019). Packs are purged 1 day after `sync_until` (hourly job),
and when a user has more than 5. A credited session's practice session stays like any other.
Account deletion removes all of it; the export lists the offline sessions (see "Your data").

## Stats
`GET /api/me/stats` → `{"xp", "level", "streak_days", "stars_total", "skills_completed",
"sessions_played", "accuracy"}` (accuracy 0..1 over all answered questions).
Since cycle 16, `sessions_played` and `accuracy` count practice sessions only (not "Fix my
mistakes" sessions).

## Weekly goals & streak shields (since cycle 36)
A player may pick a **weekly goal** and earns **streak shields** by reaching it.

**Day and week rules.** Everything uses the same day as the practice streak (`streak_days`,
`last_active_date`): the **UTC** date. A week runs **Monday 00:00 UTC to Sunday 24:00 UTC**;
`week_start` is that Monday (`YYYY-MM-DD`). (The leaderboard week uses Europe/Madrid; the goal week
deliberately follows the streak day, not the leaderboard.)

**Goal.** `WeeklyGoal = {"kind": "sessions" | "stars", "target": int} | null`. Allowed values:
`sessions` with target `3`, `5` or `7`; `stars` with target `5`, `10` or `20`; or `null` (no goal,
the default for every player).

**What counts** — exactly what counts for the practice streak, nothing else:
- `sessions`: +1 for every finished session that counts for the streak: a practice session or a
  "Fix my mistakes" session with ≥1 answered question. Sessions finished with 0 answers, the daily
  challenge, world exams, lessons and duels never count (none of them gives a streak day; see
  "Daily challenge", "World exams", "Duels").
- `stars`: the **rise** of the skill's best stars by a practice finish: `max(0, session stars −
  the skill's best stars before)`. Replaying a skill without beating its best, "Fix my mistakes"
  sessions (always 0 stars), the daily challenge, exams (exam unlocks give no stars) and duels add
  0. So the stars of a week can never exceed the stars actually won.
- Progress is counted for every player, with or without a goal. Setting or changing the goal
  mid-week applies from now on but keeps this week's progress (e.g. 2 sessions done on Monday,
  goal "3 sessions" set on Tuesday → 2/3). Clearing the goal also keeps the counters.

**Reaching the goal** — at most **once per user and week**:
- It is checked at every counting finish and when `PATCH /api/me` sets a goal: if the week is not
  reached yet and the progress of the current goal's kind is ≥ its target, the week becomes
  reached. It never "un-reaches" (changing or clearing the goal later keeps `reached: true`, and a
  second goal reached in the same week gives nothing).
- Rewards, once: **+30 XP** (`weekly_bonus_xp`) and **one streak shield** (max 2 held; at 2 the
  shield is not given and `shield_earned` is `false`).
- **XP decision**: the bonus follows the existing rule "all XP that raises `users.xp` is recorded as
  an XP event" (like practice and daily-challenge XP). So it counts for the level, the level badges,
  the all-time **and** weekly leaderboards (at the reach time, Madrid week) and friends'
  `weekly_xp`; it appears in the export `xp_history` with `source: "weekly_goal"`.
- Race-safe: finishes and `PATCH /api/me` lock the user row; the week row is marked reached with a
  conditional update (`reached_at IS NULL`), and the bonus XP event is unique per user and week in
  the database, so concurrent finishes reach the goal exactly once.

**Streak shields** (`streak_shields`, 0–2):
- A shield bridges **exactly one missed UTC day**. They are spent automatically, server-side, at
  the next counting finish: if the last active day was `k + 1` days ago (`k` missed days, `k ≥ 1`),
  the stored streak is ≥ 1 and the player holds **≥ k** shields, `k` shields are spent and the
  streak continues (`streak + 1`, the missed days themselves add nothing). With fewer shields than
  missed days the streak breaks as before (restarts at 1) and **no shield is spent**. Examples:
  1 missed day + 1 shield → saved, 0 shields left; 2 missed days + 2 shields → saved, 0 left;
  2 missed days + 1 shield → streak back to 1, the shield is kept.
- Spending happens before earning: a shield earned by the same finish never bridges the gap that
  finish closed.
- Displayed streak: everywhere `streak_days` is shown (`User`, stats, friends, streak badge
  progress, export) a streak stays alive while `last_active_date ≥ today − 1 − streak_shields`
  (a gap the held shields can still bridge if the player plays today). Players with 0 shields see
  exactly the old rule. Streak badges use the same streak (best ever = max of the stored streak
  and the longest run of active days).
- When a finish spends shields, `shield_used_notice` is set to the streak (days) it saved — the
  streak just before the gap — until acknowledged (a later spend overwrites it).
- No double-spend: spending is computed and written inside the finish transaction with the user
  row locked.

**Endpoints and fields**
- Every `{user}` response (register, login, `GET /api/auth/me`, change-password, `PATCH /api/me`)
  gains:
  - `weekly_goal`: `WeeklyGoal` (null = no goal);
  - `weekly_progress`: `{"week_start": "2026-12-14", "value": 2, "reached": false}` — the current
    week; `value` is the progress of the goal's kind (sessions, or stars risen); with no goal it
    is the **sessions** count; always present;
  - `streak_shields`: int 0..2;
  - `shield_used_notice`: `null` or the number of streak days a shield saved (show "Your shield
    saved your N-day streak" once, then acknowledge).
- `PATCH /api/me` accepts `weekly_goal`: omitted = unchanged; `null` = no goal; otherwise exactly
  `{"kind", "target"}` with an allowed pair. Anything else → 400 `validation_error`: wrong JSON
  types, missing `kind`/`target`, extra fields, other kinds/targets (`"Sessions"`, `4`, `"3"`,
  `3.0`, stars `7`, sessions `10`…) — message for a well-typed but not allowed pair:
  `"weekly_goal must be {kind: sessions, target: 3|5|7}, {kind: stars, target: 5|10|20} or null"`.
  The response is `{user, "weekly_goal_reached_now": bool, "shield_earned": bool,
  "weekly_bonus_xp": 0 | 30}` (the extra fields are `false`/`0` unless this PATCH reached the
  goal, e.g. "3 sessions" set when 3 sessions are already done this week).
- `POST /api/me/shield-notice/seen` (auth, no body) → `{user}` with `shield_used_notice: null`.
  Idempotent.
- `GET /api/me/weekly-history` (auth) → the last 8 weeks, **oldest first**, the current week last:
```json
{"weeks": [{"week_start": "2026-10-26", "goal": WeeklyGoal, "value": 0, "reached": false}, …,
           {"week_start": "2026-12-14", "goal": {"kind": "sessions", "target": 3}, "value": 2,
            "reached": false}]}
```
  Always 8 entries. `goal` = the goal in force at the end of that week (the reached goal for a
  reached week; `null` = no goal); `value` = progress of that goal's kind (sessions when `goal` is
  null); weeks without any activity have `value: 0`.
- Session finish (`POST /api/sessions/{id}/finish`, practice and mistakes) gains:
  `weekly_progress` (as in `User`, after this finish), `weekly_goal_reached_now: bool` (this finish
  reached the goal), `shield_earned: bool` (a shield was added), `weekly_bonus_xp: 0 | 30`,
  `streak_shields: int` (held after this finish) and `shields_spent: int` (0..2, spent by this
  finish). `xp_gained` stays the session's own XP; `total_xp`, `level` and `level_up` include the
  bonus. `streak_days` is the streak after the shields.
- Account export gains `weekly_goals`:
  `{"goal": WeeklyGoal, "streak_shields": 1, "shield_used_notice": 4 | null,
   "weeks": [{"week_start": "2026-12-07", "sessions": 5, "stars": 3,
     "goal": WeeklyGoal, "reached_at": "RFC3339" | null, "bonus_xp": 30}]}` (every stored week,
  oldest first); `xp_history[].source` may be `"weekly_goal"`.
- Account deletion removes the goal, the shields, the notice and every weekly row (and the bonus
  XP events, like all XP events).

## Avatar & cosmetics (since cycle 40)
Every player has a simple avatar built from parts. The server owns the **catalogue** (part ids),
the **unlock rules** and the **default**; the frontend draws the art (original, simple SVG) and
the labels (5 languages). There are no purchases and no currency.

`Avatar` (all eight fields always present, every value a part id of its category):
```json
{"face": "tone_3", "hair": "curly", "hair_color": "brown", "eyes": "round", "mouth": "smile",
 "accessory": "none", "background": "sky", "frame": "none"}
```

**Catalogue** (catalogue order = display order; 🔒 = earned, see "Unlock rules"):

| category | part ids |
|----------|----------|
| `face` (skin tone, 6) | `tone_1` `tone_2` `tone_3` `tone_4` `tone_5` `tone_6` (lightest → deepest) |
| `hair` (8) | `none` `short` `curly` `long` `ponytail` `bun` `afro` `spiky` |
| `hair_color` (8) | `black` `brown` `chestnut` `blonde` `ginger` `grey` `blue` `pink` |
| `eyes` (5) | `round` `happy` `wink` `sleepy` `sparkle` |
| `mouth` (5) | `smile` `grin` `open` `tongue` `calm` |
| `accessory` (9) | `none` `glasses` `sunglasses` `bow` `cap` `flower`, 🔒 `headphones` 🔒 `crown` 🔒 `star_clip` |
| `background` (8 + 18) | `sky` `mint` `sun` `peach` `lilac` `rose` `ocean` `night`, then 🔒 one planet per world in curriculum order: `planet_numbers` `planet_addition_subtraction` `planet_multiplication_division` `planet_fractions_decimals` `planet_percent_ratio` `planet_integers_powers` `planet_algebra_1` `planet_geometry` `planet_algebra_2` `planet_trigonometry` `planet_calculus` `planet_statistics` `planet_coordinates` `planet_exp_log` `planet_adv_calculus` `planet_logic_matrices` `planet_algebra_3` `planet_function_study` (= `planet_<world_key>`; may reuse the Learn page's planet art) |
| `frame` (2) | `none`, 🔒 `gold` |

Suggested colours (the frontend may tune them): `tone_1..6` `#FFE3CC #F6C9A2 #E0A878 #C08552
#8E5A34 #5B3A24`; hair `black #2B2B2B`, `brown #6B4226`, `chestnut #8B4A2B`, `blonde #E8C46A`,
`ginger #D2691E`, `grey #A0A0A0`, `blue #3B7DD8`, `pink #E86FA6`; backgrounds `sky #BFE3FF`,
`mint #C8F2DC`, `sun #FFE9A8`, `peach #FFD3BA`, `lilac #DCCBFF`, `rose #FFC9D9`, `ocean #9ED6E0`,
`night #2E3A66`. Part ids are a closed set for this version; a client meeting an unknown id
(newer server) draws that category's first part. The ids of the lockable parts (`headphones`,
`crown`, `star_clip`, `planet_*`, `gold`) are unique across all categories (`none` is not).

**Unlock rules** (server-side; all other parts are free for everyone). Every rule follows an
**earned badge** (see "Badges"), so an unlock is never lost (badges are never revoked):

| part | condition `kind` | unlocked when | `progress` (while locked) |
|------|------------------|---------------|---------------------------|
| `crown` (accessory) | `worlds_completed`, target 3 | 3 `world_complete_*` badges earned ("Finish 3 worlds") | world-complete badges earned |
| `star_clip` (accessory) | `streak`, target 7 | badge `streak_7` earned (a 7-day streak, best ever) | the current streak |
| `headphones` (accessory) | `badges`, target 10 | 10 badges earned (any kind) | badges earned |
| `planet_<world_key>` (background) | `world_completed`, `world_key` | badge `world_complete_<n>` of that world earned (≥2 stars on every skill) | skills with ≥2 stars in that world, target = its skill count |
| `gold` (frame) | `level`, target 10 | badge `level_10` earned (level 10) | the current level |

`progress` is `{"current", "target"}` with `0 ≤ current < target` while locked (clamped, like
badge progress) and `null` once unlocked. Badges are awarded at session/duel/exam/daily finishes
and at server start, so a part unlocks with the badge.

**Default.** The stored avatar may be empty (`null` in the database):
- a **new player** (registered from cycle 40) gets a random friendly avatar at registration, made
  of free parts only (`frame: "none"`), stored at once;
- an **existing player** (no stored avatar) gets a **deterministic default derived from their
  user id**: free parts only, `frame: "none"`, the same every time (the server computes it with a
  fixed hash of the id; it never changes until the player saves their own avatar).
- `PATCH /api/me` with `"avatar": null` goes back to that id-derived default.

So every API response carries a concrete `Avatar` object (never `null`) wherever an avatar is
documented: clients don't need to derive anything. (A client talking to an older server that
lacks the field should draw a neutral placeholder.)

**Where avatars appear** — the field `avatar: Avatar` is added to:
- every `{user}` (register, login, `GET /api/auth/me`, change-password, `PATCH /api/me`,
  shield-notice seen);
- leaderboard `entries[]` (both scopes; not `me`);
- `Friend`, `IncomingRequest`, `OutgoingRequest` (all friends endpoints and the
  `POST /api/friends/requests` responses);
- `Duel.friend` (`{"username", "level", "avatar"}`; the caller's own avatar is `User.avatar`)
  and `DuelStats.head_to_head[]`;
- the teacher's class roster: `Pupil` (`GET /api/teacher/classes/{id}`).
Privacy: an avatar is a cosmetic choice, not personal data beyond that; it is shown wherever the
username already is. Each list is built with the same single query as before (no per-row query).

**Endpoints**
- `GET /api/me/avatar-parts` (auth) →
```json
{"avatar": Avatar,
 "categories": [
   {"key": "face", "parts": [{"id": "tone_1", "unlocked": true, "condition": null, "progress": null}, …]},
   …,
   {"key": "accessory", "parts": [
      {"id": "crown", "unlocked": false,
       "condition": {"kind": "worlds_completed", "target": 3},
       "progress": {"current": 1, "target": 3}}, …]},
   {"key": "background", "parts": [
      {"id": "planet_numbers", "unlocked": true,
       "condition": {"kind": "world_completed", "world_key": "numbers"}, "progress": null}, …]},
   {"key": "frame", "parts": [{"id": "none", …},
      {"id": "gold", "unlocked": false, "condition": {"kind": "level", "target": 10},
       "progress": {"current": 4, "target": 10}}]}]}
```
  Categories always in the order `face, hair, hair_color, eyes, mouth, accessory, background,
  frame`; parts in catalogue order. `condition` is `null` for free parts and set for lockable
  parts (also once unlocked, to show "earned by …"). `condition.kind` ∈ `worlds_completed`,
  `streak`, `badges`, `level` (with `target`) and `world_completed` (with `world_key`, no
  target); clients must tolerate unknown kinds (show just the lock). The frontend writes the
  condition text ("Finish 3 worlds", "Reach a 7-day streak", "Earn 10 badges", "Complete
  <world title>", "Reach level 10").
- `PATCH /api/me` accepts `avatar`: omitted = unchanged; `null` = back to the id-derived default;
  otherwise an object with **exactly** the eight fields, each a string. Errors (400
  `validation_error`, nothing is changed — the other fields of the same PATCH neither):
  - wrong JSON types, a missing field, an extra field → the usual "Invalid request body: …"
    messages;
  - a part id that is not in that category's catalogue (`"crown"` as `face`, `"Crown"`, `""`) →
    `message` exactly `AVATAR_PART_UNKNOWN`;
  - a known part that is locked for the caller → `message` exactly `AVATAR_PART_LOCKED`.
  The response is the usual PATCH response with the new `user.avatar`.
- Session finish (`POST /api/sessions/{id}/finish`, practice and mistakes) gains
  `new_cosmetics: [part id]` — the lockable parts unlocked since the last time they were
  announced, in catalogue order; usually `[]`. Each unlock is announced **exactly once** per
  player: the finish records it (unique per user and part, same transaction, so two concurrent
  finishes never both announce it). Show one "New look unlocked!" toast per finish that has a
  non-empty list. A part unlocked by a badge earned outside a practice session (duel, exam, daily
  challenge, server start) is announced by the next session finish. Parts that players already had
  when cycle 40 was deployed were recorded silently by migration 0018 (no toast for old progress).
- Account export gains `avatar`:
  `{"avatar": Avatar, "is_default": false, "unlocked": [{"id": "crown", "announced_at": "RFC3339"}]}`
  (`avatar` = the effective avatar; `is_default` = nothing stored (id-derived default);
  `unlocked` = the recorded unlocks, oldest first).
- Account deletion removes the stored avatar (it lives on the user row) and every recorded unlock.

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
| `world_complete_1` … `world_complete_11` | `globe` | `worlds` | ≥2 stars on every skill of world N (curriculum order; since cycle 6, was ≥1) [skills with ≥2 stars in that world] |
| `mastery_world_1` … `mastery_world_11` | `crown` | `mastery` | 3 stars on every skill of world N [skills with 3 stars in that world] |
| `level_5`, `level_10`, `level_20` | `level` | `level` | reach level N [current level] |
| `exam_passed` | `shortcut` | `exams` | (since cycle 11) pass any world's skip exam with 12/12 — title "Shortcut!" [exams passed, target 1] |
| `first_duel` | `duel` | `duels` | (since cycle 12) play your first duel to the end (a `finished` duel in which you played) — title "Challenger" [duels played, target 1] |
| `duel_wins_5`, `duel_wins_25` | `trophy` | `duels` | (since cycle 12) win N duels (forfeit wins count) — titles "Duelist", "Champion" [duels won] |
| `daily_3`, `daily_7`, `daily_30` | `calendar` | `daily` | (since cycle 14) a daily-challenge streak of N Madrid days (best ever) — titles "On a roll", "Week warrior", "Monthly master" [current daily streak] |
| `mistakes_fixed_10` | `bug` | `mistakes` | (since cycle 16) fix 10 distinct mistake topics in "Fix my mistakes" — title "Bug fixer" [distinct topics fixed, `fixed_total` of `GET /api/mistakes`]; awarded by the next session finish (any session kind, also duels/daily) or at startup |
| `homework_hero` | `homework` | `classroom` | (since cycle 33) 10 class assignments done (see "Classroom": status `done`, counted over the assignments of the classes the user is in now, open or closed) — title "Homework hero" [assignments done]; awarded by the next session/exam finish or at startup |

Icon keys are a closed set: `play`, `target`, `sessions`, `flame`, `star`, `globe`, `crown`, `level`,
`shortcut` (since cycle 11), `duel`, `trophy` (since cycle 12), `calendar` (since cycle 14), `bug` (since cycle 16), `homework` (since cycle 33) (the frontend draws them; the same
icon may appear with different numbers/colours). Categories: `sessions`, `streak`, `stars`,
`worlds`, `mastery`, `level`, `exams` (since cycle 11), `duels` (since cycle 12), `daily` (since
cycle 14), `mistakes` (since cycle 16), `classroom` (since cycle 33; last in the catalogue). "Fix my mistakes" sessions count for the streak and level
badges only (plus `mistakes_fixed_10`). Exams, duels and daily challenges never count for the session, star, world or mastery
badges (daily-challenge XP does count for the level badges). New badges may be appended later;
clients must tolerate unknown keys/icons/categories.

## Leaderboards
`GET /api/leaderboard?period=week|all&scope=global|friends` (auth; `period` defaults to `week`
and `scope` to `global` when omitted; any other value of either → 400 `validation_error`) →
```json
{"period": "week", "scope": "global",
 "week_start": "2026-11-30T00:00:00+01:00", "week_end": "2026-12-07T00:00:00+01:00",
 "entries": [{"rank": 1, "username": "ana", "level": 4, "xp": 340, "avatar": Avatar}],
 "me": {"rank": 12, "xp": 90} | null}
```
- `week`: XP earned from `week_start` (Monday 00:00 Europe/Madrid, ISO week, DST-aware; offset
  `+01:00` or `+02:00`) up to `week_end` (next Monday 00:00 Madrid = when the week resets; use it
  for the countdown). `week_start`/`week_end` are omitted for `period: "all"`.
- `all`: all-time XP (= the user's total `xp`).
- `entries`: top 50, ordered by `xp` desc, then username (case-insensitive). `level` is the user's
  overall level (from total XP), `xp` is the XP in the period. Ties share the rank and the next
  rank skips (competition ranking: 1, 2, 2, 4). Users with 0 XP in the period and
  users with `show_on_leaderboard: false` never appear in `entries` (not even in their own list).
  Since cycle 31 **admin accounts follow the same rule as everyone** (listed when they have XP
  and `show_on_leaderboard` is true; before they were always excluded).
- `me`: the caller's rank and period XP, computed as if listed (rank = 1 + number of listed users
  with more XP), so it is also present when the caller is hidden or outside the top 50. `null`
  when the caller has 0 XP in the period (since cycle 31 admins have a `me` like anyone).
- XP history: every finish records an XP event (amount = `xp_gained`, time = finish time); existing
  finished sessions were backfilled from `practice_sessions` (idempotent). Since cycle 14 a
  completed daily challenge records one too (once per challenge), so its XP counts here.
  Since cycle 36 a reached weekly goal records its +30 XP bonus once per week, so it counts here
  too.
- Only username, level, avatar (since cycle 40) and numbers of other users are exposed (no ids,
  no emails).
- `scope` (since cycle 8) echoes the scope. `scope=friends`: the same shape, but the candidates are
  the caller **and** their friends only, and **everyone** in that circle is listed — friends and the
  caller even with `show_on_leaderboard: false` (the flag only hides you from strangers), admins
  (like anyone) and users with 0 XP in the period (shown with `xp: 0`). Same
  ordering, competition ranking and top-50 cut. `me` is never `null` in the friends scope (rank
  within the circle, also at 0 XP). A user without friends gets just themselves.

## Friends (since cycle 8)
Mutual friendships, created by request + accept. **No chat or free text between users**: friends
only see each other's username, level, XP, weekly XP, streak, stars and badges count. There is no
user search or listing endpoint — you must know the exact username. Admins can be friends like
anyone. All endpoints require auth (`CurrentUser`: 401 / 403 `password_change_required` as usual).

`IncomingRequest = {"id": 12, "username": "bob", "level": 3, "created_at": "RFC3339", "avatar": Avatar}`
`OutgoingRequest = {"id": 13, "username": "cid", "created_at": "RFC3339", "avatar": Avatar}`
`Friend`:
```json
{"username": "bob", "level": 3, "xp": 450, "weekly_xp": 80, "streak_days": 2,
 "stars_total": 17, "badges_count": 5, "last_active_date": "2026-12-05" | null,
 "since": "RFC3339", "avatar": Avatar}
```
`avatar` (since cycle 40, also in both request shapes): see "Avatar & cosmetics".
- `level` from total `xp` (same formula as `User`); `weekly_xp` = XP earned in the current
  leaderboard week (Monday 00:00 Europe/Madrid, same bounds as the week leaderboard);
  `streak_days` = the current streak (0 once it is broken, like `User.streak_days`; since cycle 36
  the friend's held shields keep it alive the same way — the shield count itself is not shown);
  `stars_total` = sum of best stars per skill; `badges_count` = earned badges;
  `last_active_date` = UTC date (`YYYY-MM-DD`) of the last finished session with ≥1 answer, `null`
  if none; `since` = when the friendship started.
- Usernames are shown with their stored capitalization.

Endpoints:
- `POST /api/friends/requests` `{"username": "Bob"}` →
  - **201** `{"status": "pending", "request": OutgoingRequest}` — a new request was created; or
  - **200** `{"status": "accepted", "friend": Friend}` — the target had already sent *you* a
    request: it is accepted instead (their request disappears, you are now friends).

  `username` is trimmed; it must then look like a username (3–24 chars `[A-Za-z0-9_]`) else 400
  `validation_error`. Lookup is case-insensitive. Errors, checked in this order:
  1. more than **30 calls per hour** per user (every call that has a valid JSON body counts,
     including failed ones) → 429 `rate_limited`;
  2. no such user → 404 `not_found`;
  3. yourself → 400 `cannot_friend_self`;
  4. already friends → 409 `already_friends`;
  5. you already sent this user a request that is still pending → 409 `request_pending`
     (a pending request *from* them is accepted instead, see the 200 above);
  6. you already have **20 pending outgoing** requests → 429 `too_many_pending` (since cycle 9;
     was `rate_limited`) (`message`: "you already have 20 pending friend requests; cancel one to
     send a new one"). Not time-based: cancelling a sent request frees a slot immediately.
- `GET /api/friends/requests` → `{"incoming": [IncomingRequest], "outgoing": [OutgoingRequest]}`,
  both newest first (by `created_at`, then `id`); `incoming` at most 200 (the count in
  `User.incoming_friend_requests` is exact).
- `POST /api/friends/requests/{id}/accept` (no body; recipient only) → 200 `{"friend": Friend}`.
- `POST /api/friends/requests/{id}/decline` (no body; recipient only) → 204. The request is deleted;
  the sender is not told (it just disappears from their outgoing list) and may ask again later.
- `DELETE /api/friends/requests/{id}` (sender only: cancel) → 204.

  For these three: unknown or non-numeric id, or a request the caller is not part of → 404
  `not_found`; the wrong side (the sender accepting/declining, the recipient cancelling) → 403
  `forbidden`. A request that was already answered/cancelled no longer exists → 404.
- `GET /api/friends` → `[Friend]` (bare array), sorted by `weekly_xp` desc, then username
  (case-insensitive).
- `DELETE /api/friends/{username}` → 204: removes the friendship for both sides (case-insensitive
  username). Not friends or unknown user → 404 `not_found`. Either side may remove; the other side
  is not notified. You can send a new request afterwards. Since cycle 12 it also cancels every
  open duel between the two (`end_reason: "unfriended"`).

Concurrency: requests are unique per pair of users (in either direction) and the two user rows are
locked while a request is created, so crossed requests sent at the same time always end in exactly
one friendship.

## Duels (since cycle 12)
A friend challenges a friend on one skill: both answer the **same 10 questions**, each at their own
time (asynchronous). **No chat or free text**: a duel carries no message; after it the players can
only send one predefined reaction each. Duels are visible only to their two players (there is no
admin view). Admin accounts can duel their friends like anyone (as in the friends leaderboard).
Duels give **no XP, no stars, no best times**, never count for the streak, `last_active_date`,
`sessions_played`, the leaderboards or the session/star/world/mastery badges. Only the duel badges
(see "Badges") and the duel stats below change. All endpoints require auth (`CurrentUser`: 401 /
403 `password_change_required` as usual). Users are named by `username` (no ids, no emails).

Rules:
- **Only between friends.** The skill must be **unlocked for both** players (same unlock rule as
  the curriculum, including worlds opened by exam).
- The 10 questions are generated **once** when the duel is created (same generators as a practice
  session of that skill, easiest first) and stored: both players get exactly the same questions in
  the same order. Same answer checker, tolerance and figures as practice. **No lesson, explanation
  or diagnosis during play** (`explanation` / `diagnosis` are `null` in answer responses); the
  review shows them once the viewer's play is over.
- Each player has one **play**: `start` begins it (the clock starts), `finish` ends it. A play
  lasts at most **30 minutes** (and never past the duel's `expires_at`): after its `deadline`
  answers are refused (409 `duel_expired`) and the play is closed automatically with the answers
  given (unanswered = wrong, time = until the deadline). A started play always counts as played.
- **Score** = correct answers. Higher score wins; equal score → the **shorter total time**
  (`duration_ms`, server clock, `finish − start`) wins; same score and same time → **draw**.
- **Lifecycle**: `pending` (the friend has not accepted yet) → `active` (accepted) → `finished`.
  - The challenger may play right away (while `pending`); the challenged friend plays after
    accepting.
  - The challenged friend may **decline** (`pending` → `declined`); the challenger may **cancel**
    while `pending` (→ `cancelled`).
  - `pending` expires **48 h** after creation (→ `expired`, no result, even if the challenger
    already played).
  - `active` lasts **72 h** after acceptance. When both have played the duel is `finished` at
    once. At the end of the 72 h: whoever did not play **loses by forfeit** (`finished`,
    `forfeit: true`); if neither played → `expired`, no result.
  - **Unfriending** cancels every open (`pending`/`active`) duel between the two
    (→ `cancelled`, `end_reason: "unfriended"`, no result).
  - Expired/forfeited duels are closed automatically the next time either player loads or acts
    on a duel (or loads their user).
- **Limits**: at most **5 open** (`pending` + `active`) duels per user, counting both sides
  (429 `too_many_duels`, for the caller or for the friend); at most **one open duel per pair of
  friends**, whoever challenged (409 `duel_exists`).
- **Result privacy**: the friend's score, time, outcome, reactions and question-by-question
  ✓/✗ are shown **only once the duel is `finished`** — i.e. after both played (or after a
  forfeit). While you have not played, you only see whether your friend has already played
  (`friend.state`), never their numbers; after you played you see "waiting for <friend>" until
  they finish.
- **Reactions**: once the duel is `finished`, each player may send **one** reaction from a fixed
  set (no text, cannot be changed): `well_played` (👏 "Well played"), `rematch` (🔥 "Rematch?"),
  `good_game` (🤝 "Good game"). Anything else → 400 `validation_error`; a second one → 409
  `already_reacted`. The frontend owns the emoji/labels (5 languages).
- **Rematch**: one call creates a new duel on the same skill with the caller as challenger (all
  creation rules apply). Allowed from a `finished` duel only.

`Duel`:
```json
{"id": "uuid", "status": "pending" | "active" | "finished" | "declined" | "cancelled" | "expired",
 "role": "challenger" | "challenged",
 "friend": {"username": "bob", "level": 3, "avatar": Avatar},
 "skill": {"id": 8, "key": "add_within_100", "world_key": "addition_subtraction",
           "title": L10n},
 "total": 10,
 "created_at": "RFC3339", "accepted_at": "RFC3339" | null,
 "expires_at": "RFC3339" | null, "ended_at": "RFC3339" | null,
 "action": "respond" | "play" | "resume" | "wait" | "none",
 "me": DuelSide, "friend_side": DuelSide,
 "outcome": "win" | "loss" | "draw" | null, "forfeit": false,
 "end_reason": null | "played" | "forfeit" | "declined" | "cancelled" | "unfriended" | "expired",
 "reactions": {"me": "well_played" | "rematch" | "good_game" | null,
               "friend": "well_played" | "rematch" | "good_game" | null},
 "rematch_of": "uuid" | null}
```
`DuelSide = {"state": "not_started" | "playing" | "finished", "correct_count": 7 | null,
"duration_ms": 95000 | null, "deadline": "RFC3339" | null}`

- `role`: the caller's side; `friend`: the other player (stored capitalization, current level,
  current avatar since cycle 40; the caller's own avatar is `User.avatar`).
- `expires_at`: end of the current phase (`pending`: created + 48 h; `active`: accepted + 72 h);
  `null` once closed. `ended_at`: when it closed, `null` while open.
- `action` (for the caller): `respond` = a `pending` challenge sent to you (accept/decline);
  `play` = you can start your play; `resume` = your play is running; `wait` = you played, waiting
  for your friend (or, as challenger, for them to accept); `none` = closed. `respond`, `play` and
  `resume` count in `User.duels_waiting` / `waiting`.
- `me`: your own play. `correct_count`/`duration_ms` are set once your play is finished;
  `deadline` while it is running (else `null`).
- `friend_side`: the friend's play. `state` is always given (so "waiting for bob" can be shown);
  `correct_count` and `duration_ms` are `null` unless `status == "finished"` and they played;
  `deadline` is always `null`.
- `outcome`, `reactions.friend`: `null` unless `status == "finished"` (`reactions.me` is always
  yours). `forfeit`: `true` when finished because one player did not play in time.
- `end_reason`: `null` while open; `played` (both played), `forfeit`, `declined`, `cancelled`
  (by the challenger), `unfriended`, `expired`.

`DuelStats`:
```json
{"wins": 4, "losses": 2, "draws": 1, "played": 7,
 "head_to_head": [{"username": "bob", "wins": 3, "losses": 1, "draws": 0, "avatar": Avatar}]}
```
Counts over `finished` duels (forfeits included; a forfeit loss counts as a loss). `played` =
wins + losses + draws. `head_to_head`: one entry per **current friend** with at least one finished
duel, sorted by username (case-insensitive).

Endpoints:
- `GET /api/duels/skills?friend=<username>` → skills you can duel this friend on (unlocked for
  both), curriculum order:
  `{"friend": "bob", "skills": [{"id": 8, "key": "add_within_100", "world_key":
  "addition_subtraction", "title": L10n}]}` (may be empty). `friend` missing/invalid → 400
  `validation_error`; unknown user → 404 `not_found`; yourself → 400 `validation_error`; not a
  friend → 403 `not_friends`.
- `POST /api/duels` `{"friend": "Bob", "skill_id": 8}` → **201** `{"duel": Duel}`. `friend` is
  trimmed and must look like a username, `skill_id` an integer (else 400 `validation_error`).
  Errors, checked in this order: unknown user → 404 `not_found`; yourself → 400
  `validation_error`; not friends → 403 `not_friends`; unknown skill → 404 `not_found`; skill
  locked → 409 `duel_skill_locked` with extra field `"locked_for": "you" | "friend" | "both"`
  (nothing else is revealed); an open duel with this friend already exists → 409 `duel_exists`
  with extra field `"duel_id"`; 5 open duels already → 429 `too_many_duels` with extra field
  `"limit_for": "you" | "friend"`.
- `GET /api/duels` →
  `{"duels": [Duel], "stats": DuelStats, "waiting": 2}` — every open duel of the caller plus the
  50 most recently closed ones, newest first (`created_at`, then id); `waiting` = same number as
  `User.duels_waiting`.
- `GET /api/duels/{id}` → `{"duel": Duel}`.
- `POST /api/duels/{id}/accept` (challenged only, `pending`) → `{"duel": Duel}` (`active`).
- `POST /api/duels/{id}/decline` (challenged only, `pending`) → `{"duel": Duel}` (`declined`).
- `POST /api/duels/{id}/cancel` (challenger only, `pending`) → `{"duel": Duel}` (`cancelled`).
- `POST /api/duels/{id}/start` (no body) → starts your play (idempotent: while it is running it
  returns the same questions and deadline; use the review to see what you already answered):
```json
{"duel_id": "uuid", "total": 10, "started_at": "RFC3339", "deadline": "RFC3339",
 "questions": [{"id": "uuid", "index": 0, "kind": "numeric" | "choice", "input": "integer",
   "prompt": L10n, "expression": "47 + 38 = ?", "choices": null, "figure": Figure | null}]}
```
  (practice question shape). Allowed for the challenger while `pending` or `active`, for the
  challenged player while `active`; else 409 `duel_wrong_state` (also when your play is already
  finished).
- `POST /api/duels/{id}/answer` `{question_id, answer, question_index?}` → same shape and validation as the
  practice answer, with `correct_answer`, `explanation` and `diagnosis` **always `null`** (the
  answers are only revealed by the review):
  `{"correct": false, "correct_answer": null, "explanation": null, "diagnosis": null,
   "answered": 3, "correct_count": 2}`. Play not started or already finished → 409
  `duel_wrong_state`; past the play `deadline` → 409 `duel_expired`; unknown/malformed question
  id → 404 `not_found`; question already answered → 400 `validation_error`.
- `POST /api/duels/{id}/finish` (no body) → ends your play:
```json
{"duel": Duel, "correct_count": 8, "total": 10, "duration_ms": 95000, "expired": false,
 "new_badges": [Badge]}
```
  Unanswered questions count as wrong. `expired`: finished after the deadline (time capped at
  it). No `stars`, `xp_gained`, `level`, `streak_days` or `new_record`. If your friend already
  played, `duel` is now `finished` with the outcome. `new_badges`: duel badges just earned by
  you (usually `[]`). Play not started or already finished → 409 `duel_wrong_state`.
- `GET /api/duels/{id}/review` → your questions:
```json
{"duel_id": "uuid", "finished": true, "total": 10, "answered": 10, "correct_count": 8,
 "questions": [ReviewQuestion + {"friend_correct": true | false | null}]}
```
  `finished` = your play is over (or the duel is closed). While your play is running it behaves
  like a running exam review (answered questions show `your_answer`/`correct`/`correct_answer`,
  unanswered ones `correct_answer: null`; `explanation`/`diagnosis` `null` for all). Afterwards
  everything is shown with diagnoses. `friend_correct`: your friend's ✓/✗ for that question, only
  when `status == "finished"` (else `null`; also `null` for a question they left unanswered, and
  their answers themselves are never sent). Before your play has started on an open duel → 409
  `duel_wrong_state` (the questions are not revealed before the clock starts).
- `POST /api/duels/{id}/reaction` `{"reaction": "well_played" | "rematch" | "good_game"}` →
  `{"duel": Duel}`. Not `finished` → 409 `duel_wrong_state`; already reacted → 409
  `already_reacted`; anything else in `reaction` → 400 `validation_error`.
- `POST /api/duels/{id}/rematch` (no body) → **201** `{"duel": Duel}` (new duel, same skill,
  caller = challenger, `rematch_of` = this duel). Not `finished` → 409 `duel_wrong_state`; then
  the same errors as `POST /api/duels` (`not_friends`, `duel_skill_locked`, `duel_exists`,
  `too_many_duels`).

For every `{id}` endpoint: unknown/malformed id or a duel the caller is not part of → 404
`not_found`; the wrong side (e.g. the challenger accepting) → 403 `forbidden`; wrong status → 409
`duel_wrong_state`.

Concurrency: creating a duel locks both user rows (id order) and a unique index allows one open
duel per pair, so two crossed challenges end in exactly one duel (the other gets `duel_exists`).
Actions on a duel lock its row; unfriending locks both users and cancels the pair's open duels in
the same transaction.

## Live Match (since cycle 51)
A real-time game for 2–30 players, with an account or, where the host allows it, without (see "Guests"): everybody gets the same questions at once, the
fastest correct answers score most. No XP, stars, streak, badges or leaderboard effect; no chat.
A host who only hosts is not counted among the 30. Rooms live in the API's memory (at most 200) and
are lost when it restarts; finished matches are stored (`live_matches`, `live_match_players`).
Rules in full: `docs/cycles/cycle-51.md`, `docs/cycles/cycle-52.md`.

`code`: 6 characters of `ABCDEFGHJKMNPQRSTUVWXYZ23456789`, any case on input. Page: `/live/<CODE>`.

### REST (auth)
- `GET /api/live/topics` → `{"skill_ids": [..]}`: the skills that can be played (their generator gives
  enough choice / integer / decimal / fraction / ratio / time questions), in curriculum order. In a match a
  topic with few questions may repeat one, after at least 10 others.
- `GET /api/live/mine` → `{"code": "ABC234" | null}`: the open room the caller hosts, else the newest
  they are in. A room they left doesn't count.
- `GET /api/live/open` (since cycle 55) → `{"rooms": [{"code", "skill_ids", "questions", "pace", "players", "max_players": 30}]}`:
  the rooms the caller may join and is not in, whose host made them open: in the lobby, not locked nor full, and the host not
  away for 2 minutes or more.
  Newest first, at most 50. It says nothing about who is there. Limit `RATE_LIMIT_LIVE_OPEN`.
- `POST /api/live` `{"skill_ids": [1–5 distinct], "questions": 5|10|15|20,
  "pace": "quick"|"normal"|"notebook", "host_plays": true, "guests": false, "open": false}` (all required but
  `guests`, since cycle 52, and `open`, since cycle 55) → **201** `{"code"}`.
  Topics locked for the host are allowed. 400 `validation_error`; 409 `live_room_open` (field `code`)
  while the caller hosts an open room; 429 `live_busy` when the server has 200 rooms (or is stopping).
- `GET /api/live/{code}` → `{"code", "host": {"name", "avatar": Avatar | null}, "guests": false, "phase",
  "players", "max_players": 30, "skill_ids", "skills", "questions", "pace", "can_join", "member", "reason"}`
  (`skills`: only without a session, else null; see "Guests"). `reason`: `null` |
  `"removed"` | `"started"` | `"locked"` | `"full"` (members can always return). Unknown or closed →
  404 `not_found`. `member`: the caller is in the room (a reload goes straight back).

### Guests (since cycle 52)
A room created with `"guests": true` lets people without an account in. It never changes afterwards. Names are hidden there, see "Hidden names".

Without a session, a room without guests, an unknown, closed or malformed code all give the same 401
`unauthorized`. In an open room with guests:
- `GET /api/live/{code}` → as with a session, plus `"skills": [{"id": 4, "key": "add_within_20",
  "world_key": "addition_subtraction", "title": L10n}]` (guests can't read the curriculum). `can_join` and `reason` are
  this guest's when `mc_guest` is valid for the room.
- `POST /api/live/{code}/guest` (the body, if any, is ignored; `Origin` checked as for the socket, 403) → **201**
  `{"code"}` and the cookie `mc_guest` (random 256-bit token; `HttpOnly; Secure; SameSite=Lax; Path=/api/live/<CODE>;
  Max-Age=14400`; `Secure` as for the session cookie). With a valid token of this room: 200, the same token again.
  409 `live_not_joinable` with `reason` (`started` | `full` | `locked` | `removed`); with a session 409
  `already_logged_in`. The player joins when the socket connects.

The server keeps only the token's hash, in the room's memory. It opens that room's socket and nothing else, and ends with
the room. A token nobody plays with lasts 2 minutes; there are at most 60 of them per room (then the oldest goes). A session, when
there is one, always wins over `mc_guest`. A removed guest's token stays, to be refused.

A guest never becomes host. While nobody with an account can take over, the role waits, and the host can return even to
a locked lobby. Guests are never stored; a match in which no account played is not stored at all.

### Hidden names and open rooms (since cycle 55)
In a room created with `guests` or `open` true (`names_hidden`, never changes) everybody is a number, to everybody, the host
included: `name` is `P<id>` and `avatar` null. A member with an account may show their own name and avatar to the whole room with
`show_name` (only in the lobby; off when they join). Outside the room (REST) the host is always a number. The host lists the room or
takes it off the list with `open` (lobby; `true` only where names are hidden).

### WebSocket `GET /api/live/{code}/ws`
Session cookie, or else `mc_guest` valid for this room (401 otherwise, also when the room is gone: after a failed
reconnection a guest's client asks `GET /api/live/{code}` again). Refused before the upgrade: `Origin` missing or not this host (403), no session (401),
password change pending (403), rate limit (429). Connecting joins the room, or returns to it with the
same points and tries. JSON text messages; the client's at most 1 KiB (longer or binary → `error`
`bad_message`) and about 10 per second (bursts of 20). The server pings every 20 s and drops a
connection silent for 45 s; the session (not a guest's token) is checked again every 60 s.

| Close code | Meaning (never reconnect) |
|---|---|
| 4000 | room closed, the server is stopping, or the answer to `leave` |
| 4001 | replaced by a newer connection of the same user |
| 4003 | removed by the host |
| 4004 | unknown or closed room |
| 4005 / 4006 / 4007 | already started / full / locked |
| 4008 | too many messages |
| 4010 | the session is no longer valid |

Any other close (1013 = the client read too slowly, 1006…): reconnect after 0.5 s, growing to 5 s.

#### Server → client
`state` is a full personal snapshot, sent on connect and at every phase or lobby change (in a match,
connections and disconnections only to the host). Fields that don't apply are `null`.
```json
{"type": "state", "code": "ABC234",
 "phase": "lobby|countdown|question|reveal|sudden_intro|results",
 "me": {"id": 3, "name": "ane", "guest": false, "shows_name": false, "host": true, "plays": true, "score": 8, "position": 2 | null,
   "tries_left": 3 | null, "done": false, "correct": true | false | null, "points": 5 | null,
   "in_sudden_death": false},
 "settings": {"skill_ids": [4, 9], "questions": 10, "pace": "normal", "host_plays": true,
   "guests": false, "open": false, "names_hidden": false},
 "host_away": false,
 "skills": [{"id", "key", "world_key", "title": L10n}] | null,
 "locked": false, "max_players": 30, "player_count": 12, "connected_count": 11,
 "players": [{"id": 3, "name": "ane", "avatar": Avatar, "host": true, "connected": true,
   "plays": true}] | null,
 "topics": [{"skill_id": 4, "new_to_me": true, "new_to": 5 | null}] | null,
 "round": 4 | null, "sudden_death": false, "sudden_round": null, "ends_in_ms": 41200 | null,
 "question": Question | null, "answered": 7 | null, "answering": 12 | null,
 "answer": "12" | null, "explanation": L10n | null, "round_first": {"id": 3, "name": "ane"} | null,
 "top": [{"id": 3, "name": "ane", "avatar": Avatar, "score": 8, "position": 1}] | null,
 "top_more": 0 | null, "winners": [3] | null, "expires_in_ms": 1700000 | null}
```
- `id`s are numbers inside the room, never user ids. `players`: everybody in `lobby` and `results`, the
  host always; it never carries points. In a room with guests the host's entries also have `guest`: bool. `topics`: only in `lobby`; `new_to` (players who have the topic
  locked; not guests) only for the host. `player_count` / `connected_count` don't include a host who only hosts.
- Since cycle 52: `skills` only for guests, in every phase. `host_away`: in a room with guests, no member with an account is
  here (5 s after the last one dropped), so nobody can lead it; during a match the players learn it with the next phase.
  A host who leaves the lobby of such a room when no other account is connected closes it (4000).
- `question` (as in practice, without answer) in `question` and `reveal`; `answer`, `explanation` and
  `round_first` only in `reveal`. `tries_left` is null for who doesn't answer this round.
- `me.correct`: `true` once answered right, `false` when out of tries (or, in `reveal`, when every try
  was wrong), else null. `me.points`: this round's, only in `reveal` (null in sudden death).
- `top`: positions 1–3 with points, at most 5 entries; `top_more` = how many more share those places.
  Nobody else's lower position is ever sent. `position` is null until somebody has scored.
- `winners` only in `results`; empty when nobody scored. `expires_in_ms` in `lobby` and `results`.

`progress` `{answered, answering, ends_in_ms}`, during a question · `answer_result` `{round, correct,
tries_left}`, only to its author · `invalid_answer` `{round}`: malformed, no try used · `reaction` `{id,
name, reaction}` · `error` `{code}`: `not_host`, `not_enough_players`, `room_full`, `wrong_phase`,
`invalid_settings`, `unknown_player`, `bad_message`, `internal`.

#### Client → server
`{"type": …}`: `answer {round, answer, elapsed_ms}` · `leave` · `show_name {show}` (since cycle 55; lobby, with an account, where names are hidden) · `reaction {reaction}` (`well_played` |
`rematch` | `good_game`; in `lobby`, `reveal` and `results`, one per second, else ignored). Host only:
`start` · `lock {locked}` · `open {open}` (since cycle 55; lobby) · `remove {id}` · `settings {skill_ids, questions, pace, host_plays}` (lobby,
all required; `guests` may be sent, but another value than the room's is `invalid_settings`) · `end` (results with the points so far, no sudden death) · `again` (results → lobby).
Late or repeated answers are ignored without an error.

### Rounds and time
Countdown 3 s before every question, reveal 4 s, `sudden_intro` 4 s (then the usual countdown).
Question time / most time left after the first correct answer: quick 30 / 10 s, normal 60 / 20 s,
notebook 120 / 40 s. Tries: 1 for choice, 3 for typed answers. Points 5, 3, 2, then 1, by answer time.

Answer time = `elapsed_ms` (whole ms from the question being drawn to sending, going on after a
reconnection) clamped to [`server_ms` − allowance, `server_ms`], where `server_ms` = arrival − start of
the question for everybody, and allowance = min(median of the connection's last 5 round trips +
150 ms, 1500 ms). Missing or invalid → `server_ms`; equal times → order of arrival. An answer that
arrives up to 1500 ms after the end counts when its answer time is within the time. The round ends when
every connected player has finished; a dropped one counts as connected for 5 s.

Sudden death (a tie for first place with points): one try per question; after the first correct answer
1500 ms for one still on its way, then the lowest answer time wins. 5 questions without a winner, or the
host's `end`, share the win. With fewer than two tied players connected it waits 15 s, then the one
who is there wins.

Host gone 30 s (5 min in the lobby), or leaving: the member with an account who joined first among those connected takes over. A match or
its results with nobody connected for 2 minutes closes, and so do a lobby not started and results after
30 minutes. Who leaves during a match is out of the ranking unless they return before it ends.

## Daily challenge (since cycle 14)
One challenge per player per **day**, where a day is a Europe/Madrid calendar day (midnight to
midnight local time, DST-aware: the same rule as the weekly leaderboard; a day is 23 h on the last
Sunday of March and 25 h on the last Sunday of October). The day is written `YYYY-MM-DD`.

Rules:
- **8 questions**, mixed from skills the player has **unlocked** (the curriculum unlock rule;
  never a locked skill) **and already studied** (since cycle 25, suggestion #10: practised at
  least once, earned stars, or in a world opened by a passed exam — an unlocked skill the player
  hasn't started never comes up; if nothing is studied yet, the unlocked skills are used), made by the same generators, answer checker, tolerance and figures as
  practice. Generated **once**, at the first `start` of the day, and stored: resuming or reloading
  always gives the same questions in the same order.
- Mix (server-side, documented for QA): skills with < 3 stars are *learning* skills, 3-star skills
  are *review* skills. When the player has both: 6 learning + 2 review questions; otherwise all 8
  from the kind they have. Learning skills are drawn (distinct skills first; when there are fewer
  skills than questions they repeat as evenly as possible) with weight
  `1 + 2·(3 − stars)` plus 4 when the skill was practised in the last 7 days, so weak and recently
  practised skills come up most; review skills are drawn evenly. Difficulty follows the stars on
  the question's skill (positions inside a 10-question practice session, 0 = easiest):
  0 stars → 0–3, 1 star → 2–5, 2 stars → 4–7, 3 stars → 6–9. A **brand-new player** (no practised
  skill and no passed exam) only gets world 1 questions. Questions are shuffled.
- **15-minute limit** from `start` (`expires_at`). Answers after it → 409 `daily_expired`. An
  expired challenge is closed automatically (with the answers given in time) the next time the
  user loads the daily status or calls `start`/`finish`; `finish` on it returns 200 with
  `expired: true`.
- **No lesson, hint, explanation or diagnosis during play** (answer responses carry `null`); the
  review shows explanations and diagnoses after the challenge is finished.
- A challenge belongs to the day it was **started**: one started at 23:55 can still be played
  until 00:10, and counts for the day before; the new day's challenge can already be started.
- **Completed** = finished (by `finish` or by expiry) with **≥ 1 answered** question. Unanswered
  questions count as wrong. A challenge finished with 0 answers is done for the day but not
  completed (no XP, no streak day).
- **Reward (once per day, no farming):** completing gives **30 XP**, plus **20 XP** more when
  `correct_count ≥ 7` (out of 8), so 0, 30 or 50 XP. The XP is added to the user's `xp` (level)
  and recorded as an XP event at the finish time, so it **counts in the weekly and all-time
  leaderboards** like practice XP. It never changes skill stars, best scores, best times, the
  practice streak (`streak_days`), `sessions_played`, or any session/star/world badge.
- **Daily streak**: consecutive Madrid days with a completed challenge (separate from the practice
  `streak_days`). `current` counts back from today, or from yesterday while today's challenge is
  not completed yet; a missed day resets it to 0. `best` is the longest run ever.
- Daily badges: `daily_3` "On a roll", `daily_7` "Week warrior", `daily_30` "Monthly master"
  (best daily streak ≥ 3 / 7 / 30; see Badges).
- Admins may play like anyone (since cycle 31 they appear on leaderboards like anyone).
- Concurrency: a unique `(user, day)` row plus the user row lock make a double `start` return the
  same challenge, and a double `finish` give XP exactly once (the second gets 400).

`User.daily_challenge_pending` (bool, every `{user}` response): `true` while today's challenge is
not done (not started yet, or in progress) — for the header/nav dot. `false` once today's
challenge is finished (or expired).

`DailyStatus` = `GET /api/daily-challenge` (auth) → today's state:
```json
{"day": "2026-12-07", "state": "new" | "in_progress" | "done",
 "challenge_id": "uuid" | null, "total": 8, "time_limit_minutes": 15,
 "started_at": "RFC3339" | null, "expires_at": "RFC3339" | null,
 "answered": 0, "correct_count": 0,
 "completed": false, "expired": false, "xp_gained": null,
 "next_challenge_at": "2026-12-08T00:00:00+01:00",
 "streak": {"current": 4, "best": 9},
 "xp_complete": 30, "xp_bonus": 20, "bonus_threshold": 7}
```
- `state`: `new` (no challenge today: call `start`), `in_progress` (started, time left: resume
  with `start` or `GET …/review`; countdown to `expires_at`), `done` (finished or expired).
- `challenge_id`, `started_at`, `expires_at` are `null` for `new`. `answered` /
  `correct_count`: so far (`in_progress`) or final (`done`); `0` for `new`.
- `completed`, `expired`, `xp_gained`: final values when `done` (`xp_gained` 0, 30 or 50);
  `false`/`false`/`null` otherwise.
- `next_challenge_at`: next Madrid midnight (when a new challenge becomes available), Madrid
  offset like the leaderboard's `week_end` — the countdown target.
- `streak`: the daily-challenge streak (see Rules).

Endpoints (all auth; `CurrentUser` rules as usual):
- `GET /api/daily-challenge` → `DailyStatus` (closes an expired challenge first).
- `POST /api/daily-challenge/start` (no body) → 200
```json
{"challenge_id": "uuid", "day": "2026-12-07", "total": 8, "resumed": false,
 "started_at": "RFC3339", "expires_at": "RFC3339",
 "questions": [{"id": "uuid", "index": 0, "skill_id": 7, "kind": "numeric" | "choice",
   "input": "integer", "prompt": L10n, "expression": "47 + 38 = ?",
   "choices": ["10","12"] | null, "figure": Figure | null}]}
```
  Creates today's challenge, or returns today's running one unchanged (`resumed: true`, same ids,
  same questions, same `expires_at`; use `GET …/review` to see which are already answered).
  Today's challenge already finished or expired → 409 `daily_done`.
- `POST /api/daily-challenge/{id}/answer` `{question_id, answer, question_index?}` → same shape and validation as
  the practice answer: `{"correct", "correct_answer": null, "explanation": null, "diagnosis": null,
  "answered", "correct_count"}` (`correct_answer`/`explanation`/`diagnosis` always `null`; the
  answers are only revealed by the review). Unknown/other user's/
  malformed challenge or question id → 404 `not_found`; finished challenge → 400
  `validation_error`; question already answered → 400 `validation_error`; past `expires_at` → 409
  `daily_expired`.
- `POST /api/daily-challenge/{id}/finish` (no body) →
```json
{"challenge_id": "uuid", "day": "2026-12-07", "correct_count": 7, "total": 8,
 "completed": true, "expired": false, "xp_gained": 50, "total_xp": 1250, "level": 4,
 "level_up": false, "streak": {"current": 5, "best": 9},
 "new_badges": [Badge], "duration_ms": 312000}
```
  `duration_ms`: server clock, start to finish (capped at `expires_at`). No `stars`,
  `new_record`, `unlocked_skill_ids` or `streak_days` (practice streak) fields. `new_badges`:
  daily badges and any level badge the XP reached. Unknown/other user's → 404 `not_found`;
  already finished → 400 `validation_error`.
- `GET /api/daily-challenge/{id}/review` (owner only, else 404) →
```json
{"challenge_id": "uuid", "day": "2026-12-07", "finished": true, "completed": true,
 "expired": false, "total": 8, "answered": 8, "correct_count": 7, "xp_gained": 50,
 "started_at": "RFC3339", "expires_at": "RFC3339",
 "questions": [ReviewQuestion + {"skill_id": 7}]}
```
  Same rules as the exam review: while running, answered questions show `your_answer`, `correct`,
  `correct_answer`; unanswered ones have `correct_answer: null`; `explanation` and `diagnosis`
  are `null` for all. After finishing, everything is shown with diagnoses. `xp_gained` is `null`
  while running.

## Suggestions
Private feedback from a user to the admins (not chat: never visible to other users).

`Suggestion`:
```json
{"id": 7, "text": "More fraction games please", "status": "pending",
 "reason": null, "created_at": "RFC3339", "reviewed_at": null,
 "applied_at": null, "applied_version": null}
```
`status`: `pending` | `accepted` | `rejected` | `applied` (since cycle 19). `reason`: the admin's
note (always set when `rejected`, optional when `accepted`, `null` while `pending`; kept when it
becomes `applied`). `reviewed_at`: time of the last accept/reject review, `null` while pending
(unchanged when marked applied).
Since cycle 19: `applied_at` (RFC3339, when it was marked applied) and `applied_version` (the
MathClass version it shipped in, e.g. `"a1b2c3d"`) — both `null` unless `status` is `applied`.
Lifecycle: `pending` → `accepted` | `rejected` (re-reviewable between those two) → only an
`accepted` suggestion can become `applied`; `applied` is **final** (no further review).

- `POST /api/suggestions` (auth) `{"text": "..."}` → 201 `{"suggestion": Suggestion}`.
  `text` is trimmed; it must be a string of 10–1000 characters (Unicode characters, after
  trimming) without control characters other than newline/tab → else 400 `validation_error`.
  Stored with the user's current `locale` and `status: "pending"`.
  A user may have at most **5 pending** suggestions: the 6th → 429 `rate_limited`
  (`message`: "you already have 5 pending suggestions; wait until they are reviewed").
- `GET /api/suggestions/mine` (auth) → `[Suggestion]` (bare array): the caller's own suggestions,
  newest first (by `created_at`, then `id`), at most 100.

Status-change notices (since cycle 19). The author sees each status change (`accepted`,
`rejected`, `applied`) once, on the next visit. The server remembers per suggestion the last
status the author has seen:
- `GET /api/suggestions/unseen` (auth) → `[Suggestion]` (bare array, same shape as `mine`): the
  caller's own suggestions whose current `status` is not `pending` and differs from the last
  status the author has seen; newest change first (by `applied_at`/`reviewed_at`, then `id`), at
  most 100. Usually `[]`. Never contains other users' suggestions.
- `POST /api/suggestions/seen` (auth) `{"ids": [7, 9]}` → `{"marked": 2}`: marks the current
  status of those suggestions as seen. `ids`: array of at most 100 integers (else 400
  `validation_error`); ids that are not the caller's, unknown, pending or already seen are
  ignored silently (`marked` counts only the rows changed). Idempotent. A later status change
  (e.g. `accepted` → `applied`, or a re-review) makes the suggestion unseen again.
Suggestions reviewed before cycle 19 count as already seen (no flood of old notices); ones
marked `applied` afterwards (including back-filled ones) appear as unseen once.

Admin only (`is_admin`, else 403 `forbidden`):
- `GET /api/admin/suggestions?status=pending|accepted|rejected|applied|all` (`status` defaults to
  `all` when omitted; any other value → 400 `validation_error`) →
```json
{"counts": {"pending": 3, "accepted": 10, "rejected": 2, "applied": 7},
 "suggestions": [{"id": 7, "text": "...", "status": "pending", "reason": null,
   "created_at": "RFC3339", "reviewed_at": null, "applied_at": null, "applied_version": null,
   "username": "ana", "locale": "eu"}]}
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
  `not_found`. Since cycle 19: an `applied` suggestion can't be reviewed any more → 409
  `suggestion_wrong_state` (checked after body validation).
- `POST /api/admin/suggestions/{id}/applied` (since cycle 19) `{"version"?: string | null}` →
  `{"suggestion": AdminSuggestion}` with `status: "applied"`, `applied_at` = now and
  `applied_version` = `version`. A JSON body is required (`{}` is fine), like the other admin
  writes. `version` is trimmed; omitted/`null`/empty → the running build's version (the `version`
  of `GET /api/health`, cut to 40 characters); else at most 40 characters, no control characters
  → else 400 `validation_error`. Only an `accepted` suggestion can be marked applied: `pending`,
  `rejected` or already `applied` → 409 `suggestion_wrong_state` (so a second call is a 409 and
  changes nothing). Unknown or non-numeric id → 404 `not_found`. Anonymous → 401, non-admin →
  403 `forbidden`.

## Classroom (since cycle 33)
Teachers create classes, pupils join them with a code, teachers follow their pupils' progress and
give **assignments** (a skill to practise or a world's skip exam). **No messaging or free text
between users**: the only user-written text is the class name (validated like a username, see
below); everything else is usernames, numbers, keys and fixed translated texts. Leaderboards are
unchanged. All endpoints require auth (`CurrentUser`: 401 / 403 `password_change_required` as
usual).

### Roles
- **Teacher**: a user with `is_teacher: true` (in every `{user}`). Only the admin grants or
  revokes it (see "Classroom admin" below). A teacher keeps playing like any user and may also be
  a pupil of *other* teachers' classes.
- **Pupil**: any user who joined a class (a teacher too). At most **3 classes** per user.

### Limits
| What | Max | Error |
|------|-----|-------|
| active (not archived) classes per teacher | 10 | 409 `limit_reached`, `limit: "teacher_classes"` |
| classes a user is a member of | 3 | 409 `limit_reached`, `limit: "joined_classes"` |
| pupils per class | 50 | 409 `limit_reached`, `limit: "class_pupils"` |
| open assignments per class | 20 | 409 `limit_reached`, `limit: "open_assignments"` |

`limit_reached` body: `{"error": "limit_reached", "message": "…", "limit": "<name>", "max": 10}`.
Rate limits (429 `rate_limited`, see "Rate limits"): `RATE_LIMIT_CLASS_JOIN` 10 per 10 min per
user for preview + join together (**every** call counts, also wrong codes and invalid bodies:
this is the brute-force guard for join codes); `RATE_LIMIT_CLASS_WRITES` 30 per hour per teacher
(create, rename, new code, archive, remove a pupil); `RATE_LIMIT_ASSIGNMENTS` 60 per hour per
teacher (create, close). Rate limits are checked first, before the body/code is looked at.

### Class name
`name` is trimmed, then it must be **1–40 characters** (Unicode characters) made only of letters
(any alphabet, accents included), digits, single spaces and the punctuation `- _ . ' ’ ( ) º ª #`;
no control characters, no two spaces in a row; and it must not contain a blocked (offensive)
word. Else 400 `validation_error`. Names don't have to be unique.

Blocked-word rule (`has_blocked_word`, five languages en/es/eu/ca/gl), applied to the name
after folding it: lowercase, Unicode NFD with all combining marks (accents) removed (`ñ` is the
one exception and is kept, so "coño" is blocked but "cono", a cone, is not), and the look-alikes
`0→o 1→i 3→e 4→a 5→s @→a $→s`. The name is blocked if, after folding, (a) any whole word is on
the list (words are split at every non-letter/digit; a run of single letters such as "k a k a"
or "f-u-c-k" counts as one word), or (b) the letters/digits with all separators removed contain
one of a short list of distinctive substrings ("fuck", "cunt", "nigga", "hijoputa", "hostia",
"gilipoll", ...; innocent words containing one, such as "Scunthorpe", are exempt). So "FÚCK",
"fúck", "k4ka", "Ó-s-t-i-a" and "f u c k" are rejected; "Matemáticas", "Clase de 3ºA" and
"Escunthorpe" are accepted. Usernames are **not** subject to this check (only charset/length).

### Join code
8 characters from the unambiguous alphabet `ABCDEFGHJKMNPQRSTUVWXYZ23456789` (no `I L O 0 1`),
generated by the server, unique. Input is **case-insensitive**: the server trims it, removes
spaces and `-`, uppercases it; the result must be 8 characters of the alphabet, else 400
`validation_error`. Codes of archived classes never match. Regenerating the code (teacher) makes
the old one invalid at once (pupils already in the class stay).

### Shapes
`TeacherClass` (only ever sent to its teacher):
```json
{"id": 12, "name": "5B Maths", "join_code": "K7QX2MPA" | null, "created_at": "RFC3339",
 "archived_at": "RFC3339" | null, "purge_at": "RFC3339" | null, "pupils": 24,
 "open_assignments": 3}
```
`join_code` is `null` once archived; `purge_at` = `archived_at` + 30 days (when the class and its
assignments are deleted for good), `null` while active.

`Pupil` (teacher's class view; `avatar` since cycle 40) — **exactly these fields, nothing else** of the pupil (no email,
id, XP, friends, duels, suggestions, badges, sessions or answers):
```json
{"username": "ana", "joined_at": "RFC3339", "level": 4, "stars_total": 37,
 "last_active_date": "2026-12-15" | null, "current_world": "fractions_decimals" | null,
 "sessions_this_week": 5, "avatar": Avatar,
 "weak_skills": [{"skill_id": 14, "skill_key": "add_fractions", "accuracy": 0.55, "answers": 20}]}
```
- `level` from total XP (same formula as `User.level`); `stars_total` = sum of best stars per
  skill; `last_active_date` = like `Friend.last_active_date`.
- `current_world` = key of the last world (curriculum order) in which the pupil has at least one
  unlocked skill (same unlock rules as `GET /api/curriculum`), `null` only if nothing is unlocked.
- `sessions_this_week` = finished practice sessions (normal and "Fix my mistakes") since this
  week's Monday 00:00 Europe/Madrid (the leaderboard week).
- `weak_skills` = up to **3** skills with the lowest accuracy over the **last 30 days** of
  answered practice questions (normal + mistakes sessions; a mistakes question counts for its own
  skill), only skills with **≥ 10 answers** in that period and accuracy **< 0.8** (below the
  2-star level); sorted by accuracy ascending, then more answers first, then curriculum order.
  `accuracy` is 0..1 rounded to 2 decimals. Exams, duels and daily challenges are not counted.
- The pupils list is sorted by username (case-insensitive); the client sorts by any column.

`JoinedClass` (pupil side): `{"id": 12, "name": "5B Maths", "teacher": "mrs_smith", "joined_at": "RFC3339"}`

`Assignment status` (per pupil): `"not_started" | "in_progress" | "done"`.
- **Skill** assignment: `done` when the pupil finished a practice session of that skill with
  **≥ 2 stars** that was **finished after the assignment was created** (stars from before don't
  count: a pupil who already had 3 stars plays it once more). `in_progress` when the pupil
  started a practice session of that skill after the assignment was created (finished with < 2
  stars or still running). Else `not_started`. "Fix my mistakes" sessions don't count.
- **Exam** assignment (a world's skip exam): `done` when the pupil has passed that world's exam
  (at any time: an exam can only be passed once) **or** the world is completed (≥ 2 stars on
  every main skill — the exam is then not needed and can't be taken). `in_progress` when an exam
  of that world was started after the assignment was created (failed, expired or running).
  Else `not_started`.
- The status is computed live from the pupil's data; it never goes back from `done`.

`TeacherAssignment`:
```json
{"id": 31, "kind": "skill" | "exam", "skill_id": 14 | null, "skill_key": "add_fractions" | null,
 "world_key": "fractions_decimals", "title": L10n, "due_date": "2026-12-20" | null,
 "created_at": "RFC3339", "closed_at": "RFC3339" | null,
 "counts": {"not_started": 10, "in_progress": 4, "done": 10},
 "pupils": [{"username": "ana", "status": "done"}]}
```
`title` = the skill's title (skill) or the world's title (exam). `pupils` = the class's current
members (sorted like the class view). An assignment is **open** until the teacher closes it (the
due date is informative: an overdue open assignment stays open).

`PupilAssignment`:
```json
{"id": 31, "class_id": 12, "class_name": "5B Maths", "kind": "skill" | "exam",
 "skill_id": 14 | null, "skill_key": "add_fractions" | null, "world_key": "fractions_decimals",
 "title": L10n, "due_date": "2026-12-20" | null, "created_at": "RFC3339", "status": "done"}
```
Tapping opens the skill (`skill_id`) or the world's exam (`world_key`). A skill may still be
locked for the pupil (the teacher can assign any skill); it then stays `not_started`.

### Pupil endpoints
- `POST /api/classes/preview` `{"code": "k7qx-2mpa"}` → 200
  ```json
  {"class": {"name": "5B Maths", "teacher": "mrs_smith"},
   "privacy": L10n,
   "shared": ["username", "level", "stars_total", "last_active_date", "current_world",
              "sessions_this_week", "weak_skills", "skill_stars", "skill_accuracy",
              "assignment_status", "avatar"]}
  ```
  Shows what joining means **before** joining: `privacy` is a fixed text (5 languages) saying
  exactly what the teacher sees (the fields of `Pupil`, the pupil's stars and accuracy per skill
  in the per-skill overview, and their assignment status) and what they never see (email,
  friends, duels, suggestions, anything else), and that leaving is possible at any time.
  `shared` lists the same items as keys (stable; the client may render its own list from them).
  Since cycle 40 `shared` ends with `"avatar"` and `privacy` mentions the avatar.
  Same checks and errors as `join` (below) but nothing is written.
- `POST /api/classes/join` `{"code": "K7QX2MPA", "accept_privacy": true}` → **201**
  `{"class": JoinedClass}`. `accept_privacy` must be JSON `true` (the user confirmed the privacy
  text) else 400 `validation_error`. Errors, in this order:
  1. rate limit (preview + join, 10 per 10 min per user, every call counts) → 429 `rate_limited`;
  2. body / code format → 400 `validation_error`;
  3. no active class with that code → 404 `not_found`;
  4. the caller is the class's teacher → 409 `own_class`;
  5. already a member → 409 `already_member`;
  6. already in 3 classes → 409 `limit_reached` (`joined_classes`);
  7. the class has 50 pupils → 409 `limit_reached` (`class_pupils`).
- `GET /api/classes` → `{"classes": [JoinedClass]}` (joined first → last).
- `DELETE /api/classes/{id}` → **204**: leave the class. The pupil disappears from the
  teacher's views immediately (class view, assignments, per-skill overview). Not a member,
  unknown or non-numeric id → 404 `not_found`. The teacher is not notified. Rejoining later with
  the code is allowed.
- `GET /api/classes/assignments` → `{"assignments": [PupilAssignment], "done_total": 7}`: the
  **open** assignments of every class the caller is in, with the caller's own status (done ones
  included, for the ticks), sorted by `due_date` (earliest first, no date last), then
  `created_at`, then `id`. `done_total` = assignments done over all the caller's current classes
  (open and closed; the `homework_hero` badge progress).

### Teacher endpoints (`/api/teacher/…`)
Every endpoint: not a teacher → 403 `forbidden`; a class id that is unknown, non-numeric or
**not owned by the caller** → 404 `not_found` (never reveals other teachers' classes); an
assignment id that is not in that class → 404 `not_found`. Writes on an **archived** class
(rename, new code, archive, remove pupil, create/close assignment) → 409 `class_archived`; reads
still work (an archived class has no pupils). Order of checks: auth → teacher → rate limit (for
writes) → body → class ownership → archived → the rest.

- `GET /api/teacher/classes` →
  `{"classes": [TeacherClass], "limits": {"teacher_classes": 10, "class_pupils": 50, "open_assignments": 20}}`
  — active classes first (newest first), then archived ones (newest archived first).
- `POST /api/teacher/classes` `{"name": "5B Maths"}` → **201** `{"class": TeacherClass}` (new
  join code). 10 active classes → 409 `limit_reached` (`teacher_classes`).
- `GET /api/teacher/classes/{id}` → `{"class": TeacherClass, "pupils": [Pupil]}`.
- `PATCH /api/teacher/classes/{id}` `{"name": "…"}` → `{"class": TeacherClass}`.
- `POST /api/teacher/classes/{id}/code` (no body) → `{"class": TeacherClass}` with a new
  `join_code`.
- `POST /api/teacher/classes/{id}/archive` (no body) → `{"class": TeacherClass}`: every pupil
  leaves the class automatically (memberships deleted, their class slot is free again), the code
  stops working, open assignments are closed; the class and its assignments are kept read-only
  for 30 days (`purge_at`), then deleted. Not reversible. Archived classes don't count for the
  10-class limit.
- `DELETE /api/teacher/classes/{id}/pupils/{username}` → **204**: remove a pupil
  (case-insensitive username). Not a member → 404 `not_found`. The pupil is not notified (the
  class just disappears from their list) and may rejoin with the code (regenerate it to prevent
  that).
- `GET /api/teacher/classes/{id}/worlds/{world_key}` → per-skill overview of one world:
  ```json
  {"world_key": "fractions_decimals", "title": L10n, "pupils": 24,
   "skills": [{"skill_id": 14, "skill_key": "add_fractions", "title": L10n,
               "stars": [10, 4, 6, 4], "accuracy": 0.74 | null, "answers": 310}]}
  ```
  `stars[n]` = how many current pupils have exactly `n` best stars on that skill (a pupil
  without progress counts as 0; the four numbers add up to `pupils`); `accuracy` = the class's
  share of right answers on that skill over the last 30 days (same data as `weak_skills`,
  rounded to 2 decimals), `null` when `answers` is 0. Skills in curriculum order. Unknown world
  key → 404 `not_found`.
- `GET /api/teacher/classes/{id}/assignments` →
  `{"assignments": [TeacherAssignment]}`: open ones first (newest first), then at most 50
  closed ones (most recently closed first).
- `POST /api/teacher/classes/{id}/assignments`
  `{"skill_key": "add_fractions"}` **or** `{"exam_world_key": "fractions_decimals"}`, plus
  optional `"due_date": "YYYY-MM-DD" | null` → **201** `{"assignment": TeacherAssignment}`.
  Exactly one of `skill_key` / `exam_world_key` (else 400 `validation_error`); unknown key → 400
  `validation_error`; `due_date` must be a valid date from today (Europe/Madrid) up to 365 days
  ahead, else 400 `validation_error`. The same skill (or the same world's exam) already open in
  this class → 409 `assignment_exists`. 20 open assignments → 409 `limit_reached`
  (`open_assignments`).
- `POST /api/teacher/classes/{id}/assignments/{assignment_id}/close` (no body) →
  `{"assignment": TeacherAssignment}` with `closed_at` set; pupils no longer see it in their
  strip (it still counts for `done_total` / the badge). Already closed → 409 `assignment_closed`.

Concurrency: joins lock the caller's row and the class row, so the 3-class and 50-pupil limits
hold under parallel requests; creating a class or an assignment locks the teacher's row / the
class row for the 10 / 20 limits.

### Classroom admin (admin only, `is_admin`, else 403 `forbidden`)
Shown on the admin-only /claude page.
- `GET /api/admin/teachers` →
  `{"teachers": [{"username": "mrs_smith", "teacher_since": "RFC3339", "classes": 3}]}`
  (`classes` = active classes; sorted by username, case-insensitive).
- `PUT /api/admin/teachers/{username}` (no body) → 200 `{"teacher": {"username", "teacher_since", "classes"}}`:
  makes the user a teacher (case-insensitive username; idempotent — an existing teacher keeps
  `teacher_since`). The admin may make themselves a teacher. Unknown user → 404 `not_found`.
- `DELETE /api/admin/teachers/{username}` → **204**: no longer a teacher. Every active class of
  that user is **archived** (pupils leave, see archive above). Unknown user or not a teacher →
  404 `not_found`.

## Password reset (admin only, `is_admin`, else 403 `forbidden`; since cycle 47)
`login` is an email or a username, without regard to case, exactly like at login.
- `POST /api/admin/users/find` `{login}` → `{"username": "ana"}`: whose password would be reset, for
  the confirmation. Changes nothing.
- `POST /api/admin/users/reset-password` `{login}` →
  `{"username": "ana", "temporary_password": "xxxxx-xxxxx-xxxxx", "expires_at": "RFC3339"}`
  (`Cache-Control: no-store`). The password is shown only here: the server keeps its hash and never
  logs it. Every session of the user is closed, and a second reset replaces the first.

Both: empty `login` → 400 `validation_error`; unknown user → 404 `not_found`; an administrator
(also oneself) → 403 `admin_cannot_reset`; too many calls → 429 `rate_limited`.

The user logs in with the temporary password and gets `must_change_password: true`: everything else
answers 403 `password_change_required` until `POST /api/auth/change-password`. After 72 hours the
temporary password fails like any wrong one (login, change-password, account deletion); the user's
own later password never expires.

## Claude status (admin only — `is_admin`, else 403)
- `GET /api/claude/status` →
  `{"status": Status, "history": [HistoryEntry], "plans": [Plan], "control": Control}`
- `POST /api/claude/control` `{"action": "stop_after_current" | "resume"}` → `{"control": Control}`

Data comes from JSON files in `CLAUDE_STATE_DIR` (written by the Manager agent; backend only
writes `control.json`). Missing/invalid files → sensible empty defaults, never 500. Since cycle 31 `status.agents` always has
five entries, in team order: `manager`, `backend`, `frontend`, `tester`, `infra` (Infrastructure &
deployments; missing ones are filled with `{"state": "idle", "task": null, "updated_at": null}`).
```
status.json   Status = {"state": "planning|developing|testing|fixing|deploying|idle|paused",
                        "cycle": 1, "current_task": {"title","description","branch","started_at"} | null,
                        "agents": {"manager"|"backend"|"frontend"|"tester"|"infra":
                                   {"state": "working|waiting|idle", "task": "...", "updated_at"}},
                        "updated_at": "RFC3339"}
history.json  [{"cycle","title","summary","branch","commit","merged_at","qa_rounds"}]  (newest first)
plans.json    [{"id","title","description","priority": "high|medium|low",
                "status": "planned|in_progress|done"}]
control.json  {"stop_requested": false, "updated_at": "RFC3339", "updated_by": "jonbul"}
```

## Age and data retention (cycle 57, GDPR)

- `age` in `POST /api/auth/register` and `PATCH /api/me`: `{"group": "14plus" | "under14", "parent_consent": bool}`.
  `under14` without `parent_consent: true` → 400 `validation_error` (`PARENT_CONSENT_REQUIRED`). It is what the
  player or parent declares: nothing verifies it, and no date of birth is asked.
- `{user}` has `needs_age`: true until answered (accounts from before, or registered by an older app without `age`).
  The web app then shows `/age` before anything else, except the profile, privacy, goodbye and password pages.
  The API itself does not block these users, so older apps go on working.
- `GET /api/me/export` → `profile` also has `age_group`, `age_confirmed_at`, `parent_consent_at`, `last_login_at`.
- Accounts (never admins) with no login, no play and no valid session for 24 months are deleted with all their data,
  at most 20 an hour.
- `ops/purge-backups.sh` (daily, in the host user's crontab) deletes database backups before they turn 30 days old.
- The web container's access log shortens IP addresses; the host's nginx keeps full ones for about 15 days.
