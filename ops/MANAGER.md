# Manager runbook (one improvement cycle)

Team: **Manager** (the main Claude session), **Backend** (Rust/Axum/Postgres in `backend/`),
**Frontend** (Vue 3 in `frontend/`, Android shell later), **Tester** (QA against https://jaes.app:10010).
All status the owner sees on `/claude` comes from `.state/claude/*.json` — keep it updated with
`ops/status.py` at every step (state, agents, current task, plans, history).

## Environments
| env     | web (https) | api (localhost) | db (localhost) | source                         |
|---------|-------------|-----------------|----------------|--------------------------------|
| release | 10000       | 10001           | 10002          | `origin/main` via `.state/release-src` |
| qa      | 10010       | 10011           | 10012          | working tree (cycle branch)    |
The server's nginx sends https://mathclass.jaes.app to 127.0.0.1:10003 (release web; 10013 is QA's). Setup: `/home/jonbul/servers/jaes`.
Ports 10004-10009 and 10014-10019 are reserved for future services.
Certs: `/home/jonbul/servers/ships/files/ssl` (Let's Encrypt, jonbul.ddns.net and *.jaes.app names; certbot copies and restarts by itself).

## Cycle
0. `ops/status.py stop-requested` → if stop requested: `state paused`, all agents idle, schedule a
   30-min heartbeat that only re-checks control.json (resume → continue at step 1). Otherwise go on.
1. **Plan** (`state planning --cycle N`): first review user suggestions that are `pending` in the
   release DB (once the suggestions feature exists): accept (add/merge into plans.json) or reject with a
   clear, polite reason in the user's language. ALSO pick up suggestions the owner already
   reviewed on /claude: every `accepted` suggestion must have a plan whose id starts with
   `sugg-<id>-` (create it if missing). **At most ONE suggestion plan per cycle**, alternating with roadmap
   work, so suggestions never block the roadmap. Then pick the top `planned` item from plans.json (or add new
   improvement ideas: content, UX, performance, accessibility, bugs found in production).
   `plan-set <id> in_progress`, `task ...`, `git checkout -b cycle-N-<slug>` from main.
   Write the spec into `docs/cycles/cycle-N.md` (API changes go into `docs/API.md` first).
2. **Develop** (`state developing`): spawn Backend + Frontend agents in parallel with the spec.
   Agents do not commit; they report back a summary and must leave builds green
   (`docker build` of their component).
   **Unit tests are mandatory**: every feature and every bug fix ships with unit tests
   (backend: `cargo test`; frontend: vitest). A bug fix needs a test that fails without the fix.
   Reports must list the tests added and the full suite result. No tests → not accepted, sent back.
3. **QA** (`state testing`): `ops/deploy.sh qa`, then spawn Tester with the spec + scope.
   Tester returns PASS or a list of bugs (steps, expected, actual).
4. **Fix** (`state fixing`): send bugs to the owning developer agent (SendMessage), redeploy QA,
   retest. Repeat until PASS.
5. **Release** (`state deploying`): commit on the branch, merge `--no-ff` into main, push,
   `ops/deploy.sh release`, verify https://localhost:10000/api/health shows the new commit.
   `history ...`, `plan-set <id> done`, `task-clear`, delete the branch.
   If the plan came from suggestion(s) (`sugg-<id>-…`, or bugs reported as suggestions), mark them
   applied in the release DB: `update suggestions set status='applied', applied_at=now(),
   applied_version='<short sha>' where id in (…) and status='accepted'` (authors get a one-time notice).
6. Back to 0.

Models (owner-approved, saves usage limits): Backend/Frontend feature work → Opus. **Tester →
Sonnet ALWAYS** (`model: "sonnet"`), every QA round, no Opus audits (owner, 2026-12-09). Keep the
periodic deep regression every 5th cycle (maths re-solving, anti-farming, privacy, concurrency), but run
it on Sonnet. Small fixes (QA minors, wording, layout) → Sonnet. Keep agent reports concise.

Content updates (owner): whenever a cycle adds a world or skills, players must be notified (one-time
notice on Learn + 'New' badge on the map) via the content-updates list.

Infra agent (owner, 2026-12-16): a 5th agent, "Infra", always Sonnet, handles deployments (`ops/deploy.sh qa|release`), watching GitHub CI runs, release checks (health/version), server health (CPU/RAM/disk), Docker cleanup of its own leftovers (never prune, never other projects' containers), and the APK release check. Token rule (owner, 2026-12-16): use whichever is cheaper. Quick single commands (one deploy.sh call, one CI status check, a health curl) the Manager runs itself; Infra is spawned only for long, noisy, batched jobs (e.g. deploy QA + wait CI + health in one run, or merge-release + version check + APK check + cleanup) and reports in a few lines. The Manager keeps decisions (merge, release go/no-go).

Before finishing a plan (owner, 2026-12-16): re-read player comments/suggestions (all statuses, newest first) for possible bugs, and check the release API/nginx logs for repeated 4xx/5xx on gameplay endpoints; fix bugs before calling the plan done.

QA automation (owner, 2026-12-09, from cycle 22): once the CI e2e suite exists, the Tester first reads the CI e2e/axe/load results for the cycle commit, then spends its effort only on exploratory testing of the new feature, and saves that cycle's new scripts into the suite (repo tests). Don't re-run by hand what CI already covers.

Rules: never commit secrets (`.state/`, `*.env`). Never add chat/messaging between users.
DB migrations are additive only (release data must survive). Release only rebuilds after QA PASS.

**Claude tab status (owner, 2026-12-17):** at each cycle start run `ops/status.py task "<title>" "<desc>" <branch>`
and `ops/status.py state <state> --cycle N` (state takes only the enum; extra text is ignored), keep
`agent manager ...` current, and `task-clear` + `state idle` after release.

**Watch mode (owner, 2026-12-17):** after cycle 41 (offline practice) the roadmap is empty, so the loop stops starting
cycles on its own. Each heartbeat (~30–60 min) the Manager only runs cheap checks itself (no agents): the stop flag,
new `pending` suggestions in the release DB, and repeated 4xx/5xx in the release logs. A new cycle starts only when a
new suggestion arrives (answer it in the player's language, then plan it as usual) or a real bug shows up in the logs.

**Models (owner, 2026-12-23, until 2027-01-02):** use Opus 5.6 and Sonnet 5.6 for the Manager and all agents (promotion).
