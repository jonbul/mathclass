# Cycle 22 — Automated QA suite in CI (owner)

Branch `cycle-22-qa-automation`. Owner request (2026-12-09): save Tester tokens with the same or
better coverage. Turn what the Tester repeats by hand every round into a permanent suite in the repo,
run by GitHub CI on every push, and runnable locally against QA with one command. No product
features change this cycle (only test-enabling configuration, safe by default).

## Layout
- New top-level `e2e/` package (TypeScript, `@playwright/test` 1.49, `@axe-core/playwright`), own
  `package.json`/lockfile, `playwright.config.ts`, README explaining how to run and how to add tests.
- `BASE_URL` env (default `https://localhost:10010`), `ignoreHTTPSErrors`. Projects: `chromium`,
  `firefox`, `webkit` (smoke on all three), full suites on chromium, plus mobile viewport 390×844.
- Test users: each run creates its own users with a unique prefix `e2e<runid>_…`. **Never** use or
  touch `jonbul_test` or any existing user; never run against release (refuse if BASE_URL port is
  10000 or the host is the public release URL without `:10010`).
- Seeding for later skills/worlds: `e2e/seed/` script that grants progress to the run's OWN users
  through SQL on the test DB (CI: the compose db; local QA: `docker exec mathclass-qa-db-1 psql`),
  never through new production endpoints.

## Suites (tags so subsets can run: @smoke @full @i18n @a11y @deep @load)
1. **@smoke (all 3 browsers):** register, lesson, practice to the results screen, XP/stars update on
   the map, language switch (server locale saved), logout/login, one question of each kind
   (typed, choice, match, order, number line) answered by tap and by keyboard.
2. **@full (chromium):** friends (request/accept/remove), duels (challenge, accept, both play,
   result; both players get identical questions), daily challenge, exam flow, mistakes
   ("fix my mistakes"), badges, leaderboard, suggestions (create, see status; admin flows only if an
   admin test account is available in CI — otherwise skip), profile/data export/account deletion,
   PWA basics (manifest, service worker registers, offline fallback page), update notices.
3. **@i18n:** every page in en/es/eu/ca/gl: no raw i18n keys rendered, no vue-i18n missing-key
   warnings in the console, `<html lang>` correct, no English leaking where a translation exists
   (compare text against en for the main headings), Catalan has no ASCII apostrophe inside words.
4. **@a11y:** axe (wcag2a, wcag2aa, wcag21aa, wcag22aa) on every page and key states (question,
   feedback, dialogs, results) at 390 and 1280, light and dark: fail on any serious/critical.
   No horizontal page scroll at 390. Keyboard: skip link first, every interactive element shows a
   focus ring (reuse the cycle 20 focus-ring audit idea), dialogs trap focus and return it on Esc.
5. **@deep (API, chromium request context):** independent solver (do not trust the server's
   answer) for every skill: sample sessions, solve each question (typed, choice, match, order,
   number line), submit, assert the server's verdict; malformed answers → 400 without side effects;
   anti-farming (replay XP rules from docs/API.md); privacy (user B gets 404/403 on A's sessions,
   duels, reviews, exports; anonymous 401); concurrency (parallel answers/finishes count once);
   exam/daily/duel per-answer responses never contain the answer.
6. **@load:** k6 (Docker image `grafana/k6`) script in `e2e/load/`: ~50 virtual players for 60 s
   doing login → session → answers → finish; thresholds p95 < 500 ms and error rate < 1% (tune to
   the CI runner and document the numbers).

## Backend (test-enabling only, safe defaults)
- Rate limits (login/register/friends, etc.) become configurable via env vars whose defaults are
  exactly today's values; CI/QA e2e may raise them. Document in README/API.md. Tests for the config.
- Anything else the suite needs must not weaken production: no test-only endpoints in release
  builds. Prefer SQL seeding.
- Provide the independent solver for @deep (port/extend the logic from `backend/src/testmath.rs`
  into TypeScript under `e2e/`), plus the @deep and @load suites.

## CI
- New workflow `.github/workflows/e2e.yml` on push to `main`, `cycle-*`, `hotfix-*`: build the real
  stack with docker compose (a CI override file under `e2e/ci/` with a self-signed cert generated in
  the job, random DB password, raised rate limits), wait for health, seed, run suites with sharding
  (browsers/suites in parallel jobs), `retries: 1` in CI, upload the HTML report + traces on failure
  as artifacts, and write a short **job summary** (passed/failed/flaky per suite, axe violations,
  load p95). Target total wall time ≤ 20 min.
- Keep the existing `tests` workflow unchanged.

## Local runner
- `ops/e2e.sh [qa] [--tags @smoke,@a11y…]` runs the suite inside `mcr.microsoft.com/playwright:v1.49.0-jammy`
  (`--network host`) against local QA, seeds via the QA db container, removes its containers, and
  writes a concise summary to `.state/e2e/last-summary.md` (plus the HTML report path). This is
  what the Manager/Tester run instead of hand-written scripts. It must never touch other containers
  or the release stack, and never prune.

## Process after this cycle (Manager)
The Tester reads the CI e2e summary (or runs `ops/e2e.sh`) and only explores the new feature; each
cycle adds that feature's scripts to `e2e/` so coverage grows.

## Tests for the tests
- The suite must pass against the current QA build (cycle 21 release, plus this branch).
- Prove it catches regressions: e.g. a deliberate local break (wrong answer accepted, missing
  translation key, focus ring removed) makes the relevant test fail — describe in the report what
  was tried (don't commit the break).
- Unit tests for the solver helpers and the release-guard.
