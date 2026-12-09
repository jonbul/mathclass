# @load — k6 load test

`run.js` (Docker image `grafana/k6:0.55.0`): ~50 virtual players for 60 s, each looping
**login → start a practice session (count_to_20) → answer its 10 questions → finish**, with a
think time of `THINK` (0.5 s ± 50 %) between answers.

Thresholds (the run fails when one is crossed):
- `http_req_duration{kind:game}` (start / answer / finish): **p95 < 500 ms** (`P95_MS`);
- `http_req_duration{kind:login}`: p95 < 2000 ms (`LOGIN_P95_MS`) — login hashes the password
  with argon2 on purpose, so it has its own budget;
- `http_req_failed` < 1 % (`MAX_FAIL`) and `checks` > 99 %.

Users are the seeded `load_1 … load_N` of the run (`E2E_LOAD_USERS=N` when planning the seed;
`ops/e2e.sh` uses 50 when `@load` is in `--tags`), read from the run's `users.json`
(`USERS_FILE`). VU *i* plays as `load_((i−1) mod N + 1)`.

## Rate limits
By default each VU logs in **once** (first iteration) and keeps its cookie, so a run against local
QA with the production limits (`RATE_LIMIT_LOGIN_*` default 10/min per IP + login) never trips
them. The CI stack raises the limits (compose override in `e2e/ci/`), so CI may set
`LOGIN_EVERY=1` to log in at the start of every iteration. Never point it at release: the script
refuses port 10000 and the public host without `:10010`.

## Running
- Local QA: `ops/e2e.sh qa --tags @load` (seeds 50 load users, runs k6 with `--network host`,
  writes `load/results/summary.json`, the summary shows the p95).
- By hand (users already seeded):
  ```sh
  docker run --rm --network host -e BASE_URL=https://localhost:10010 -e USERS_FILE=/run/users.json \
    -e K6_INSECURE_SKIP_TLS_VERIFY=true -v "$PWD/load:/load:ro" -v "$PWD/.run/<id>/users.json:/run/users.json:ro" \
    grafana/k6:0.55.0 run /load/run.js
  ```
- CI: the e2e workflow seeds with `E2E_LOAD_USERS=50` and runs the same command against the
  compose stack (self-signed cert → `K6_INSECURE_SKIP_TLS_VERIFY=true`), uploading
  `--summary-export` JSON for the job summary.

## Numbers (local QA, 2026-12-09, build d40d10d, 50 VUs × 60 s, login once per VU)
| metric | value |
|--------|-------|
| sessions finished | 543 (5,430 answers), 6,568 requests ≈ 100 req/s |
| game requests p50 / p95 / p99 / max | 8.7 ms / 35.5 ms / 83 ms / 332 ms |
| answer p95 | 17 ms |
| login p95 (50 concurrent argon2 at start) | 1.56 s |
| failed requests | 0 % |

The GitHub runner (2 vCPU) is slower; the 500 ms budget leaves ~10× headroom over these numbers.
