# MathClass API (backend)

Rust + Axum + SQLx (Postgres, runtime queries) implementing `docs/API.md`.

## Layout
- `src/main.rs` – startup: env config, DB connect (with retry), migrations, curriculum seed, admin seed, server.
- `src/config.rs` – env vars: `DATABASE_URL`, `BIND_ADDR`, `APP_VERSION`, `COOKIE_SECURE`,
  `ADMIN_USERNAME` / `ADMIN_EMAIL` / `ADMIN_INITIAL_PASSWORD`, `CLAUDE_STATE_DIR`, `RUST_LOG`.
- `src/error.rs` – `AppError` → `{"error","message"}` JSON; `ApiJson` extractor (bad JSON → `validation_error`).
- `src/auth.rs` – argon2 passwords, session tokens (sha256-hashed in DB, 30 days), cookie, extractors
  (`AnyUser`, `CurrentUser` = blocks `must_change_password`, `AdminUser`), client IP, rate limiter.
- `src/routes/` – one file per area (auth, me, curriculum, sessions, badges, leaderboard, claude, health).
- `src/curriculum.rs` – worlds/skills content (en/es/eu/ca/gl) + idempotent upsert-by-key seeding.
- `src/generators.rs` – question generator per skill key (difficulty ramps within a session),
  shared helpers; worlds 4–6 live in `src/generators/world{4,5,6}.rs`.
- `src/answer.rs` – answer parsing (ints, decimals `.`/`,`, fractions, negatives, ratios `a:b`),
  comparison and `check_answer` (per-question `input` type + `lowest_terms` flag).
- `src/game.rs` – stars, XP, level, streak, unlock rules (pure, unit-tested).
- `src/badges.rs` – badge catalogue (5 languages), pure award/progress rules, DB award (in the finish
  transaction) and the idempotent startup backfill (XP history + deserved badges).
- `src/leaderboard.rs` – Europe/Madrid ISO-week bounds (EU DST rule, no tz database), competition
  ranking, privacy (`show_on_leaderboard`) and admin exclusion (pure, unit-tested).
- `src/progress.rs` – DB loaders for curriculum structure and user progress.
- `src/claude_state.rs` – lenient reader for the Manager's JSON files, atomic `control.json` writer.
- `migrations/` – additive SQL migrations (embedded with `sqlx::migrate!`); `0002` adds
  `session_questions.input` / `lowest_terms` (old rows: NULL/false → previous behaviour); `0003` adds
  `users.show_on_leaderboard`, `user_badges` and `xp_events` (one row per finished session, unique
  `session_id`, backfilled at startup from `practice_sessions`).

## Adding content
Append worlds/skills to `WORLDS` in `curriculum.rs` (new unique keys) and add a generator to the
`gen_table!` in `generators.rs`. A unit test fails if a skill has no generator. Never rename keys.

## Tests (no local Rust needed)
```sh
docker run --rm -v "$PWD":/src -v mathclass-cargo-registry:/usr/local/cargo/registry \
  -v mathclass-cargo-target:/src/target -w /src rust:1-bookworm cargo test
```
Clippy: same command with `sh -c "rustup component add clippy && cargo clippy --all-targets -- -D warnings"`.

## Notes
- `best_score` is the best session score as a percentage (0–100).
- Practice session start returns 200.
- A wrong `current_password` on change-password returns 401 `invalid_credentials`.
- Answers that can't be parsed as a number (numeric questions) or aren't one of the choices
  (choice questions) are rejected with 400 `validation_error` and do **not** consume the question.
- Rate limits (in-memory, per process): login 10/min per IP+login, register 10/min per IP,
  change-password 10/min per user.
