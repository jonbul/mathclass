# MathClass API (backend)

Rust + Axum + SQLx (Postgres, runtime queries) implementing `docs/API.md`.

## Layout
- `src/main.rs` – startup: env config, DB connect (with retry), migrations, curriculum seed, admin seed, server.
- `src/config.rs` – env vars: `DATABASE_URL`, `BIND_ADDR`, `APP_VERSION`, `COOKIE_SECURE`,
  `ADMIN_USERNAME` / `ADMIN_EMAIL` / `ADMIN_INITIAL_PASSWORD`, `CLAUDE_STATE_DIR`, `RUST_LOG`.
  `OFFLINE_PACK_SECRET` (cycle 41, optional): HMAC key for offline packs, ≥ 32 characters;
  unset = derived from `DATABASE_URL` (stable dev default). Never commit a real value.
  Rate limits (cycle 22, all optional, defaults = the production values below; see "Rate limits").
- `src/error.rs` – `AppError` → `{"error","message"}` JSON; `ApiJson` extractor (bad JSON → `validation_error`
  with a short stable message naming the field, via `serde_path_to_error`).
- `src/auth.rs` – argon2 passwords, session tokens (sha256-hashed in DB, 30 days), cookie, extractors
  (`AnyUser`, `CurrentUser` = blocks `must_change_password`, `AdminUser`), client IP, rate limiter.
- `src/routes/` – one file per area (auth, me, curriculum, sessions (incl. review), exams, lessons,
  badges, leaderboard, suggestions, friends, claude, health).
- `src/exam.rs` – world skip exams (cycle 11): question mix (12 questions, every skill of the world,
  harder positions), availability/reason, 24 h cooldown per world, 30 min expiry, one running exam,
  12/12 pass, and every SQL statement (a test checks none touches XP/stars/streak/sessions).
  `src/routes/exams.rs` wires them up, reusing the session answer checker/diagnosis/review; expired
  exams are closed lazily (curriculum, exam status, start). A pass inserts `world_unlocks`, which
  the unlock rule (`game::unlocked_skills`, `WorldSkills::exam_unlocked`) treats as "whole world open".
- `src/offline.rs` – offline practice (cycle 41): pack skills, HMAC signature, timing/backdating
  rules, answer list checks and SQL; `src/routes/offline.rs` wires `POST /api/offline/pack|sync`
  and credits a synced session through the normal practice finish (`sessions::finish_practice`).
- `src/account.rs` – "Your data" (cycle 15): `DELETE /api/me` statement list (children first, one
  transaction after locking the user row; a test parses every migration and fails if a table
  referencing `users`, or hanging from a deleted table, is not covered or is handled out of
  order), admin/confirm checks, and `GET /api/me/export` (caller's rows only; other users by
  username; opponent's duel play only once finished). Handlers in `routes/me.rs`.
- `src/duel.rs` – friend duels (cycle 12): pure rules (creation checks: friends only, skill unlocked
  for both, one open duel per pair, 5 open per user; lifecycle pending 48 h → active 72 h →
  finished/forfeit/expired; 30 min per play; score then time then draw; result privacy until
  finished; reactions enum; stats/head-to-head) and every SQL statement (a test checks none touches
  XP/stars/streak/sessions/users writes). `src/routes/duels.rs` wires them up (reusing the session
  answer checker/review), closes due duels lazily per user, awards `first_duel`/`duel_wins_*` to
  both players when a duel finishes. Unfriending (`routes/friends.rs`) cancels the pair's open duels.
- `src/daily.rs` – daily challenge (cycle 14): Europe/Madrid day (`leaderboard::madrid_day`, DST-aware),
  question mix (8 questions from unlocked skills only: 6 learning (< 3 stars, weighted to weak and
  recently practised skills) + 2 review (3 stars), difficulty from the stars, new players world 1
  only), 15 min limit, reward (30 XP, +20 with ≥7/8, once per day), daily streak, status, and
  every SQL statement (a test checks none touches stars/best times/practice streak/sessions; the
  only `users` write is `xp`). `src/routes/daily.rs` wires them up like world exams (user row
  lock, lazy close of expired challenges, review reusing the session code); XP goes to `users.xp`
  and `xp_events` (leaderboards). Badges `daily_3/7/30` (`badges.rs`). `User.daily_challenge_pending`.
- `src/mistakes.rs` – "Fix my mistakes" (cycle 16): pure rules (topics = skill + diagnosis code
  of the player's own wrong answers in the last 30 days from practice/mistakes sessions,
  finished exams, finished duel plays and finished daily challenges; unlocked skills only;
  ordering; the "fixed" rule = 2 correct in a row in mistakes sessions after the last
  occurrence, recorded once per occurrence in `mistake_fixes`; session plan of 10 fresh
  questions within ±1 of the failed position, preferring questions where the code is possible
  via `diagnosis::possible_codes`; reward 2 XP per correct) and every SQL statement;
  `mistakes/labels.rs` = short 5-language label per diagnosis code (a test checks all codes).
  `src/routes/mistakes.rs` = `GET /api/mistakes`, `POST /api/mistakes/start` and the topic
  bookkeeping that `routes/sessions.rs` calls when answering/finishing a `kind = 'mistakes'`
  session (user row locked). Mistakes sessions never count for skill progress/unlocks, best
  times, `sessions_played`, session badges or the daily "recently practised" weighting
  (queries filter `kind = 'practice'`); they count for the streak, XP and badge
  `mistakes_fixed_10`.
- `src/lessons/` – one hand-written lesson per skill (5 languages), `world1.rs`…`world11.rs` (world 8 and 10 examples carry a figure, two world 9/11 lessons a
  graph); tests check every example with the answer checker and every step's arithmetic with the
  exact evaluator (worlds 9–11: the floating-point evaluator in `src/testmath.rs`).
- `src/diagnosis/` – wrong-answer diagnosis: `eval.rs` (exact evaluator of the practice notation),
  `problem.rs` (parses a stored question back into a problem + solves it), per-world candidate
  heuristics in `numbers.rs` / `fractions.rs` / `percent.rs` / `integers.rs` / `world7.rs` /
  `world8.rs`; `algebra.rs` (linear expressions in x, substitution, solving) and `geometry.rs`
  (documented rounding/tolerance: circles `3.14·k` to 1 dp, rounded square roots); `CODES` lists
  every code. World 8 problems are read from the stored `figure`. Worlds 9–11 (cycle 13): `adv.rs`
  (parses and solves algebra II / trigonometry / calculus questions, world 10 from the triangle
  figure, rounded answers with tolerance 0.1), `poly.rs` (exact polynomials: parse, print,
  derivative, antiderivative), candidates in `world9.rs` / `world10.rs` / `world11.rs`. Computed on the fly (no DB column), so old answers get a diagnosis in the review too.
- `src/curriculum.rs` – worlds/skills content (en/es/eu/ca/gl) + idempotent upsert-by-key seeding.
- `src/generators.rs` – question generator per skill key (difficulty ramps within a session),
  shared helpers; worlds 4–11 live in `src/generators/world{4,…,11}.rs`. Questions may carry a
  `figure` (`src/figure.rs`, documented in docs/API.md "Figures") and a numeric `tolerance`; both
  are stored per session question (migration `0008_question_figure.sql`).
- `src/testmath.rs` (tests only) – floating-point evaluator, numeric derivative and Simpson
  integral used to verify worlds 9–11 generators, lesson steps and diagnosis claims independently.
- `src/interactive.rs` (cycle 21) – interactive kinds `match` / `order` / `number_line`: their
  data travels in the existing `choices` JSON column (no migration; decoded per `kind`), the API
  payload fields, the checker (dispatched on the kind before any numeric parsing: `"1,0"` is an
  index list, never a decimal; malformed → 400 `invalid_answer`, question not consumed) and the
  session-rule identity. Variants live in `src/generators/interactive.rs` (`slot`: positions 2, 6
  always, 0/4/8 one time in 4), re-solved independently in its tests via `src/testmath.rs`.
- `src/answer.rs` – answer parsing (ints, decimals `.`/`,`, fractions, negatives, ratios `a:b`),
  comparison and `check_answer_tol` (per-question `input` type + `lowest_terms` flag + optional
  tolerance `|given − answer| ≤ tolerance`).
- `src/game.rs` – stars, XP, level, streak, 2-star unlock rule with grandfathering of practised skills,
  best-time/new-record rule (pure, unit-tested).
- `src/suggestions.rs` – suggestion validation (text 10–1000 chars, max 5 pending, reject needs a
  reason), status filter, SQL and API shapes (pure parts unit-tested).
- `src/badges.rs` – badge catalogue (5 languages), pure award/progress rules, DB award (in the finish
  transaction) and the idempotent startup backfill (XP history + deserved badges).
- `src/leaderboard.rs` – Europe/Madrid ISO-week bounds (EU DST rule, no tz database), competition
  ranking, privacy (`show_on_leaderboard`) and admin exclusion (pure, unit-tested).
- `src/friends.rs` – friends: pure request rules (self, already friends, duplicate either direction,
  auto-accept of a crossed request, 20 pending outgoing), accept/decline/cancel permissions, list
  shapes/ordering and SQL. Writes lock both user rows in id order (crossed requests serialize).
  Leaderboard `scope=friends` = caller + friends, everybody listed (privacy flag/admin/0 XP ignored).
- `src/progress.rs` – DB loaders for curriculum structure and user progress (every loaded skill is
  "practised" = progress row or finished session → stays unlocked); idempotent best-time backfill
  run at startup.
- `src/claude_state.rs` – lenient reader for the Manager's JSON files, atomic `control.json` writer.
- `src/live/` – Live Match (cycle 51): `room.rs` = the rules as a pure state machine with injected
  time, `hub.rs` = the open rooms in memory (one task each), `guests.rs` = tokens of the players without an
  account (cycle 52; who sees which name is decided only in `room.rs`, `Public::of`); sockets in `src/routes/live.rs`.
- `migrations/` – additive SQL migrations (embedded with `sqlx::migrate!`); `0002` adds
  `session_questions.input` / `lowest_terms` (old rows: NULL/false → previous behaviour); `0003` adds
  `users.show_on_leaderboard`, `user_badges` and `xp_events` (one row per finished session, unique
  `session_id`, backfilled at startup from `practice_sessions`); `0004` adds
  `skill_progress.best_time_ms` (backfilled at startup, only ever lowered → idempotent) and
  `suggestions`; `0005` adds `lesson_views` (user_id, skill_id, seen_at; PK on both ids); `0006` adds
  `friend_requests` (pending only; unique per unordered pair) and `friendships` (`user_a < user_b`);
  `0009` adds `world_exams` (partial unique index: one unfinished exam per user), `exam_questions`
  (with `skill_id`) and `world_unlocks` (user, world); `0010` adds `duels` (partial unique index:
  one open duel per pair), `duel_questions` (shared by both players), `duel_plays`, `duel_answers`
  and `duel_reactions` (closed enum CHECK); `0011` adds `daily_challenges` (unique per user and
  Madrid day), `daily_questions` and the nullable, unique `xp_events.daily_challenge_id`;
  `0012` adds `practice_sessions.kind` (`practice` default | `mistakes`),
  `session_questions.skill_id` / `topic_code` / `difficulty` (mistakes questions) and
  `mistake_fixes` (unique per user, skill, code, last occurrence).
  `0014` adds `content_update_releases` (update id → first server run with it),
  `content_update_seen` and `content_opened` (per user, cascade on user delete; cycle 24).
  `0017` adds the weekly goal / streak shield columns on `users`, `weekly_goals` (one row per
  user and UTC week) and the unique `xp_events.weekly_goal_week` (cycle 36).
  `0021` adds `live_matches` (nothing personal) and `live_match_players` (cycle 51).

## Adding content
Append worlds/skills to `WORLDS` in `curriculum.rs` (new unique keys), a lesson in `src/lessons/`
(tests fail until every skill has one) and add a generator to the
`gen_table!` in `generators.rs`. A unit test fails if a skill has no generator. Never rename keys.
Then append an entry to `UPDATES` in `src/content_updates.rs` (cycle 24: the "New in MathClass"
notice and the `is_new` marks; its release time is recorded at the first startup with it).

## Tests (no local Rust needed)
```sh
docker run --rm -v "$PWD":/src -v mathclass-cargo-registry:/usr/local/cargo/registry \
  -v mathclass-cargo-target:/src/target -w /src rust:1-bookworm cargo test
```
Database integration tests (cycle 36, `src/weekly/db_tests.rs`) run when `TEST_DATABASE_URL`
points at an empty Postgres 17 database (migrated by the tests); without it they are skipped
(CI sets it and `REQUIRE_DB_TESTS=1`).
Clippy: same command with `sh -c "rustup component add clippy && cargo clippy --all-targets -- -D warnings"`.

## Rate limits
In-memory, per process, sliding window (`auth::RateLimiter`). Since cycle 22 each one is
configurable with two optional env vars, `<PREFIX>_MAX` (hits per window) and
`<PREFIX>_WINDOW_SECS`; unset or empty = the default, which is exactly the production value.
A value that is not a whole number between 1 and 1000000000 stops the startup (no silent
fallback); any non-default value is logged as a warning at startup. Production
(`deploy/docker-compose.yml`) sets none of them. Only test stacks raise them (the CI e2e
compose override under `e2e/ci/`, so the suites can log in/register many users quickly).

| Prefix | Limit (default) | Key |
|--------|-----------------|-----|
| `RATE_LIMIT_LOGIN` | 10 per 60 s | `POST /api/auth/login` per IP + login name; also `POST /api/auth/change-password` per user |
| `RATE_LIMIT_REGISTER` | 40 per 600 s | `POST /api/auth/register` per IP |
| `RATE_LIMIT_FRIEND_REQUESTS` | 30 per 3600 s | `POST /api/friends/requests` per user (every call counts) |
| `RATE_LIMIT_DELETE_ACCOUNT` | 5 per 900 s | `DELETE /api/me` per user (every call counts) |
| `RATE_LIMIT_EXPORT` | 10 per 600 s | `GET /api/me/export` per user |
| `RATE_LIMIT_OFFLINE_PACK` | 30 per 3600 s | `POST /api/offline/pack` per user (every call counts; cycle 41) |
| `RATE_LIMIT_LIVE_JOIN` | 60 per 60 s | `GET /api/live/{code}` and `/ws` per user (cycle 51) |
| `RATE_LIMIT_LIVE_CREATE` | 20 per 3600 s | `POST /api/live` per user (every call counts; cycle 51) |
| `RATE_LIMIT_LIVE_GUEST_LOOKUP` | 120 per 60 s | `GET /api/live/{code}` without a session, per IP (cycle 52) |
| `RATE_LIMIT_LIVE_GUEST_JOIN` | 90 per 600 s | `POST /api/live/{code}/guest` per IP (keeping a valid token is free; cycle 52) |
| `RATE_LIMIT_PASSWORD_RESET` | 20 per 600 s | `POST /api/admin/users/find` and `/reset-password`, each per administrator (cycle 47) |

E.g. `RATE_LIMIT_LOGIN_MAX=1000`, `RATE_LIMIT_LOGIN_WINDOW_SECS=60`. Count limits that are game
rules (20 pending friend requests, 5 open duels, 5 pending suggestions, exam cooldown) are not
rate limits and are not configurable. Parsing and defaults: unit tests in `src/config.rs`.

## Notes
- `best_score` is the best session score as a percentage (0–100).
- Practice session start returns 200.
- A wrong `current_password` on change-password returns 401 `invalid_credentials`.
- Answers that can't be parsed as a number (numeric questions) or aren't one of the choices
  (choice questions) are rejected with 400 `validation_error` and do **not** consume the question.
- Rate limits (in-memory, per process, sliding window): see "Rate limits" below.
- The caller's own `users` row is only locked/read through `auth::lock_caller` /
  `auth::caller_row` (a test scans the sources): a request racing an account deletion gets
  401, never 500 (cycle 16). The export closes due duels, expired exams and daily challenges
  before reading.
- Explanations and diagnosis messages are serialized with `l10n::ser_locale_decimals*`:
  decimal comma (and `; ` list separators) in es/eu/ca/gl, applied on output (cycle 15).
