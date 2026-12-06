# MathClass API contract (v1)

Base path: `/api`. JSON in/out. Errors always: `{"error": "<code>", "message": "<human text>"}`.

Error codes: `validation_error` (400), `invalid_credentials` (401), `unauthorized` (401),
`password_change_required` (403), `forbidden` (403), `not_found` (404),
`method_not_allowed` (405), `email_taken` / `username_taken` (409), `payload_too_large` (413),
`rate_limited` (429), `internal` (500). Friends (since cycle 8): `cannot_friend_self` (400),
`already_friends` (409), `request_pending` (409), `too_many_pending` (429, since cycle 9: the
20-pending-outgoing limit; cancel a sent request instead of waiting). Framework-generated errors (wrong method, body too large,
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
- `PATCH /api/me` `{locale?, show_on_leaderboard?, theme?}` → `{user}`. locale exactly `en|es|eu|ca|gl` (no
  trimming); anything else (including `""` and padded values) → 400 `validation_error`.
  `show_on_leaderboard` must be a JSON boolean (`"true"`, `1`, … → 400 `validation_error`).
  `theme` (since cycle 9) exactly `system|light|dark` (no trimming, case-sensitive); anything else
  (including `""`, `"Dark"`, numbers) → 400 `validation_error`. `null` or omitted fields are left
  unchanged. Any combination of fields may be sent together.

`User`:
```json
{"id": 1, "username": "ana", "email": "a@b.c", "is_admin": false,
 "must_change_password": false, "locale": "eu", "xp": 120, "level": 2,
 "streak_days": 3, "show_on_leaderboard": true, "theme": "system",
 "created_at": "RFC3339", "incoming_friend_requests": 2}
```
`incoming_friend_requests` (since cycle 8): number of pending friend requests the user has
received (for a nav badge); present in every `{user}` response (register, login, auth/me,
change-password, PATCH /me).
`show_on_leaderboard` (since cycle 5, default `true`): when false the user is hidden from other
people's leaderboards (see Leaderboards).
`theme` (since cycle 9, default `"system"`): UI color theme, one of `"system"` (follow the OS
`prefers-color-scheme`), `"light"`, `"dark"`. Stored per user; present in every `{user}` response.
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
              "unlocked": true, "stars": 0, "best_score": 0, "best_time_ms": 83500,
              "lesson_seen": false}]}]}
```
`best_time_ms` (since cycle 6): the user's fastest finished session on that skill that earned
**≥1 star** (score ≥60%), in milliseconds (server clock, `finished_at − started_at`); `null` when
there is none yet. Sessions finished before cycle 6 were backfilled.
`lesson_seen` (since cycle 7): per user; `true` once the user has called
`POST /api/skills/{id}/lesson/seen` for that skill (never goes back to `false`). The SPA opens the
lesson automatically before the first practice of a skill while it is `false`.

Unlock rules (since cycle 6 — 2 stars = ≥80%):
- the first skill of world 1 is always unlocked;
- the next skill in a world unlocks when the previous one has **≥2 stars**;
- the first skill of the next world unlocks when **every** skill of the previous world has
  **≥2 stars** (a world without skills never blocks);
- grandfathering: a skill the user has already practised (it has a progress row or any finished
  session) stays unlocked even if the rule above would lock it. Grandfathering does not unlock
  further skills by itself: the skill after it still needs ≥2 stars on it.
- a world's `unlocked` = its first skill is unlocked.

## Lessons (since cycle 7)
Every skill has a hand-written lesson (all five languages).

- `GET /api/skills/{skill_id}/lesson` (auth) → `Lesson`. Allowed for **unlocked** skills only:
  a locked skill → 403 `forbidden`; unknown or non-numeric id → 404 `not_found`.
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
             "steps": [{"text": L10n, "expression": "7 + 8 = 15" | null}],
             "answer": "85"},
 "tips": [L10n],
 "common_mistakes": [L10n]}
```
- `title` = the skill title (same as in the curriculum). `intro`: one or two short sentences.
- `steps`: the method, in order (2–5 items; the UI numbers them).
- `example`: one fully worked example. `prompt` is the question as it would be asked in practice
  (same wording style as session prompts); `expression` uses exactly the practice notation (see
  "Expression notation" below: fractions `3/4`, powers `2^3`, `√49`, U+2212 minus `−5`, `25%`,
  ratios `12:8`, `220 €`, shaded bars `■■□`, stars `★`). `steps` are meant to be revealed one by
  one; each has a `text` and an optional `expression` (a line of maths in the same notation, or
  `null`). `answer` is written like `correct_answer` (ASCII: `85`, `2/3`, `0.75`, `3:2`, `-5`, or a
  choice text such as `<` or `4 < √20 < 5`).
- `tips`: 1–3 items. `common_mistakes`: 1–3 items. All L10n fields have five non-empty languages.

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
  `{"correct": true, "correct_answer": "12", "explanation": L10n | null, "diagnosis": Diagnosis | null,
   "answered": 3, "correct_count": 2}`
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

  `diagnosis` (since cycle 7; the field is always present): for a **wrong** answer, the most
  likely mistake, found by per-skill heuristics that compare the answer with typical errors;
  `null` when the answer is correct or no heuristic fits (the normal `explanation` still applies).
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

- `GET /api/sessions/{session_id}/review` (auth, owner only: another user's session, an unknown
  or a malformed id → 404 `not_found`, exactly like answer/finish) → all questions of the session:
```json
{"session_id": "uuid", "skill_id": 8, "finished": true, "total": 10, "answered": 10,
 "correct_count": 8,
 "questions": [{"id": "uuid", "index": 0, "kind": "numeric", "input": "integer",
   "prompt": L10n, "expression": "47 + 38 = ?", "choices": null,
   "your_answer": "75", "correct_answer": "85", "correct": false,
   "explanation": L10n | null, "diagnosis": Diagnosis | null}]}
```
  Questions in `index` order. `your_answer` is the answer as stored (trimmed), `null` if not
  answered; `correct` is `null` for unanswered questions. `diagnosis` is the same as the answer
  response gave (computed by the same heuristics; `null` for right or unanswered questions —
  questions answered before cycle 7 get one too). While the session is **not finished**,
  unanswered questions have `correct_answer: null` and `explanation: null` (no peeking); after
  `finish` everything is shown. Works for any session of the caller (finished or not).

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
`GET /api/leaderboard?period=week|all&scope=global|friends` (auth; `period` defaults to `week`
and `scope` to `global` when omitted; any other value of either → 400 `validation_error`) →
```json
{"period": "week", "scope": "global",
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
- `scope` (since cycle 8) echoes the scope. `scope=friends`: the same shape, but the candidates are
  the caller **and** their friends only, and **everyone** in that circle is listed — friends and the
  caller even with `show_on_leaderboard: false` (the flag only hides you from strangers), admins
  (they can be friends like anyone) and users with 0 XP in the period (shown with `xp: 0`). Same
  ordering, competition ranking and top-50 cut. `me` is never `null` in the friends scope (rank
  within the circle, also for an admin or at 0 XP). A user without friends gets just themselves.

## Friends (since cycle 8)
Mutual friendships, created by request + accept. **No chat or free text between users**: friends
only see each other's username, level, XP, weekly XP, streak, stars and badges count. There is no
user search or listing endpoint — you must know the exact username. Admins can be friends like
anyone. All endpoints require auth (`CurrentUser`: 401 / 403 `password_change_required` as usual).

`IncomingRequest = {"id": 12, "username": "bob", "level": 3, "created_at": "RFC3339"}`
`OutgoingRequest = {"id": 13, "username": "cid", "created_at": "RFC3339"}`
`Friend`:
```json
{"username": "bob", "level": 3, "xp": 450, "weekly_xp": 80, "streak_days": 2,
 "stars_total": 17, "badges_count": 5, "last_active_date": "2026-12-05" | null,
 "since": "RFC3339"}
```
- `level` from total `xp` (same formula as `User`); `weekly_xp` = XP earned in the current
  leaderboard week (Monday 00:00 Europe/Madrid, same bounds as the week leaderboard);
  `streak_days` = the current streak (0 once it is broken, like `User.streak_days`);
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
  is not notified. You can send a new request afterwards.

Concurrency: requests are unique per pair of users (in either direction) and the two user rows are
locked while a request is created, so crossed requests sent at the same time always end in exactly
one friendship.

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
