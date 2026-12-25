# MathClass e2e suite

Playwright 1.55 (TypeScript) + `@axe-core/playwright` against the **real stack** (Vue/nginx →
Rust API → Postgres). Runs on every push in GitHub CI (`.github/workflows/e2e.yml`) and locally
against QA with one command (`ops/e2e.sh`). Since cycle 22 the Tester reads these results instead
of repeating the checks by hand, and each cycle adds its feature's tests here.

## Run it

```bash
ops/e2e.sh                          # everything except @load, against QA (https://localhost:10010)
ops/e2e.sh --tags @smoke            # one suite (comma-separated: --tags @smoke,@a11y)
ops/e2e.sh --tags @smoke --project webkit
ops/e2e.sh --tags @load             # k6 load test (grafana/k6 image), needs e2e/load/run.js
ops/e2e.sh --tags @full -- --headed --debug   # anything after -- goes to `playwright test`
```

It runs inside `mcr.microsoft.com/playwright:v1.55.1-jammy` (`--network host`), seeds the run's
own users into the QA db with `docker exec -i mathclass-qa-db-1 psql`, removes its containers and
writes a short summary to `.state/e2e/last-summary.md` (HTML report: `e2e/reports/html/index.html`,
traces of failures in `e2e/reports/test-results/`, open with `npx playwright show-trace …`).
Env: `E2E_WORKERS` (4), `E2E_CONTAINER_PREFIX` (`mathclass-e2e`), `BASE_URL`.

Without Docker (Node ≥ 20, browsers installed with `npx playwright install`):

```bash
cd e2e && npm ci
node seed/plan.mjs                       # prints .run/<id>
seed/apply.sh .run/<id>/seed.sql docker mathclass-qa-db-1
E2E_RUN_DIR=.run/<id> npx playwright test --grep @smoke
```

## Safety rules (enforced in code)

- **Release guard** (`lib/guard.mjs`, unit-tested): refuses `BASE_URL` on port 10000 or the public
  release host without `:10010` — in `playwright.config.ts`, the seed planner, `ops/e2e.sh` and
  the k6 script. `seed/apply.sh` refuses containers/compose args that mention `release`.
- **Own users only**: every run creates users `e2e<runid>_<role>` (run id = 6 chars [0-9a-z]) by
  SQL in the test database: argon2 password hash of a random run password, a login session
  token, and the progress the role needs. Existing users (e.g. `jonbul_test`) are never used or
  touched. `ops/e2e.sh` deletes e2e users older than 24 h (only names matching
  `^e2e[0-9a-z]{6}_`); `.run/` (git-ignored) keeps the last 10 runs' credentials.
- No new production endpoints: seeding is SQL on the test db; admin roles (`E2E_ADMIN=1`) are only
  created on the throwaway CI stack. No free text between users (the only text sent is a
  `[e2e] …` suggestion to the admins).

## Suites (tags)

| tag | where | what |
|---|---|---|
| `@smoke` | chromium, firefox, webkit, mobile (390×844 touch) | register → lesson → practice to results → XP/stars on the map → language switch (server locale) → logout/login; one question of each kind (typed, choice, match, order, number line) by tap and by keyboard, all judged right |
| `@full` | chromium | friends (request/accept/remove), duel (challenge, accept, both play, identical questions, result), Live Match (three browsers: link and Join, 5 quick questions, a reload in the middle, results, play again), daily challenge, world exam (12/12 pass unlocks the world), mistakes ("fix my mistakes"), badges, leaderboard, quit dialog, suggestions (statuses, notice, create; admin review in CI only), /claude tab menu + roadmap groups (admin, CI only), data export, account deletion, PWA (manifest, service worker, offline page, update toast), content-update notice + New badges (backdated `newcontent` role) |
| `@i18n` | chromium | every public and app page (world 12 map and chart questions included) in en/es/eu/ca/gl: no raw keys, no English where the language has its own text (compared with the frontend's message files), `<html lang>`, no i18n console warnings, Catalan without ASCII apostrophes |
| `@a11y` | chromium | axe (wcag2a/2aa/21aa/22aa) on every page + question/feedback/dialog/results states at 390 and 1280, light and dark — any serious/critical fails; no sideways scroll at 390; skip link is the first Tab stop; every Tab stop shows a focus ring; dialogs trap focus and return it on Esc; /claude tabs (admin, CI only) |
| `@deep` | `deep` project (API) | Backend's suite: independent solver for every skill, malformed answers, anti-farming, privacy, concurrency (`tests/deep/`, `lib/solver*`) |
| `@load` | k6 | Backend's `load/run.js`: ~50 players for 60 s, p95/error thresholds |
| `@unit` | `unit` project (node) | release guard, answer finder, i18n helpers, seed planner |

Every browser test also fails on uncaught page errors, console errors (CSP violations included)
and vue-i18n warnings (`lib/fixtures.ts`, allowlist for expected 4xx resource logs).

## Layout

```
playwright.config.ts   projects: unit, chromium, firefox, webkit, mobile, deep
global-setup.ts        guard + health check, writes reports/env.json
lib/guard.mjs          release guard          lib/users.ts   run users (users.json)
lib/fixtures.ts        test, loginAs, pageAs, apiAs, console guard
lib/api.ts             /api client            lib/nav.ts     skill ids, open practice
lib/answers.ts         small answer finder for the UI suites (the @deep solver is lib/solver*)
lib/play.ts            QuestionFeed + answer a question by tap/keyboard, play a session
lib/a11y.ts            AxeAudit, tab-stop focus-ring audit, dialog focus audit, overflow
lib/i18n.ts            raw keys / English leaks / ca apostrophes
lib/pages.ts           the pages @i18n and @a11y visit
seed/roles.mjs         the users every run creates (add roles here)
seed/plan.mjs          writes .run/<id>/users.json + seed.sql (+ --cleanup-sql)
seed/apply.sh          pipes SQL into the test db (docker exec or docker compose exec)
ci/                    CI compose override, up.sh/down.sh (throwaway stack), summary.mjs
                       ci/claude-state/*.json: fixture status/plans/history for /claude
load/                  k6 (@load)
tests/{smoke,full,i18n,a11y,deep,unit}/
```

## Adding tests (each cycle)

1. Need a user with some state? Add a role in `seed/roles.mjs` (skills by **key**, stars,
   friends, suggestions, a backdated `registeredAt`, …) — SQL only, never new endpoints.
2. Write `tests/<suite>/<feature>.spec.ts`, import `test`/`expect` from `lib/fixtures`, put the
   tag in the title (`… @full`). Use `loginAs(role)`, `pageAs(role)` for a second player,
   `apiAs(role)` for API checks, `QuestionFeed` + `playSession` to play questions.
3. Selectors: prefer `data-testid` / ids / roles already in the frontend; add a `data-testid` in
   the component rather than relying on styling classes.
4. New page? Add it to `lib/pages.ts` so @i18n and @a11y cover it automatically.
5. `ops/e2e.sh --tags @yourtag` until green; prove the test fails when the feature is broken.

## CI

`.github/workflows/e2e.yml` (push to `main`, `cycle-*`, `hotfix-*`): one job builds the api/web
images (buildx + GHA cache) and saves them; parallel jobs load them and start a throwaway stack
(`ci/up.sh`: compose project `mc22ci`, port 18443, self-signed cert made in the job, random DB
password, rate limits raised via `RATE_LIMIT_*_MAX` — see backend/README.md), seed, run their
slice (smoke ×4 browsers, full, i18n, a11y ×2 shards, deep ×2 shards, unit, load), upload the
JSON results (+ HTML report and traces on failure), and a final job writes the **job summary**
(passed/failed/flaky per suite and project, axe totals, k6 p95). `retries: 1` in CI.
Try the CI stack locally: `e2e/ci/up.sh mc22ci 18443 --build` … `e2e/ci/down.sh mc22ci`.

## Timings (local QA, 4 workers, cycle 22)

Whole suite (`ops/e2e.sh`, 199 tests): ≈ 11 min wall. Summed test time per slice: @smoke
chromium 93 s, firefox 128 s, mobile 97 s, webkit 347 s (software rendering, 240 s per-test
timeout); @full 226 s; @i18n 131 s; @a11y 1398 s (172 axe scans; per-test timeout 300 s);
@deep 155 s; @unit 2 s. In CI each slice runs in its own job.
