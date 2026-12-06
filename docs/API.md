# MathClass API contract (v1)

Base path: `/api`. JSON in/out. Errors always: `{"error": "<code>", "message": "<human text>"}`.

Error codes: `validation_error` (400), `invalid_credentials` (401), `unauthorized` (401),
`password_change_required` (403), `forbidden` (403), `not_found` (404),
`method_not_allowed` (405), `email_taken` / `username_taken` (409), `payload_too_large` (413),
`rate_limited` (429), `internal` (500). Framework-generated errors (wrong method, body too large,
…) use the same JSON shape.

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
- `PATCH /api/me` `{locale?}` → `{user}`. locale exactly `en|es|eu|ca|gl` (no trimming); anything else
  (including `""` and padded values) → 400 `validation_error`.

`User`:
```json
{"id": 1, "username": "ana", "email": "a@b.c", "is_admin": false,
 "must_change_password": false, "locale": "eu", "xp": 120, "level": 2,
 "streak_days": 3, "created_at": "RFC3339"}
```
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
              "unlocked": true, "stars": 0, "best_score": 0}]}]}
```
Unlock rules: first skill of world 1 always unlocked. Next skill in a world unlocks when the
previous one has ≥1 star. First skill of the next world unlocks when every skill of the previous
world has ≥1 star.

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
  decimals with `.` (e.g. `0.75`). Choices may contain the same notation (`3/8`, `−5`,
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
 "level": 2, "level_up": false, "streak_days": 3, "unlocked_skill_ids": [5]}
```
  Stars: ≥60% → 1, ≥80% → 2, 100% → 3. XP: 10 per correct + 20 bonus for 3 stars; replaying a
  skill that already had 3 stars before the session gives 2 XP per correct and no bonus.
  Skill keeps the best stars/score. Finishing twice → 400.
  Finishing with 0 answered questions → `stars` 0, `xp_gained` 0; the session is marked finished
  but doesn't count for `sessions_played`, the streak or skill progress.

## Stats
`GET /api/me/stats` → `{"xp", "level", "streak_days", "stars_total", "skills_completed",
"sessions_played", "accuracy"}` (accuracy 0..1 over all answered questions).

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
