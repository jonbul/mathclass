#!/usr/bin/env bash
# Run the e2e suite (e2e/) against local QA, inside the Playwright Docker image.
#
#   ops/e2e.sh [qa] [--tags @smoke,@a11y,...] [--project chromium] [--workers N] [-- <playwright args>]
#
# Tags: @smoke @full @i18n @a11y @deep @load @unit (default: all except @load).
#   @load runs the k6 script in e2e/load/ (Docker image grafana/k6) when it exists.
# What it does:
#   1. refuses anything but QA (https://localhost:10010; never the release stack / port 10000)
#   2. plans a run (unique users e2e<runid>_*) and seeds them into the QA db with
#      `docker exec -i mathclass-qa-db-1 psql` (only rows of those users), and deletes e2e users
#      older than 24 h (only usernames matching ^e2e[0-9a-z]{6}_)
#   3. runs Playwright in mcr.microsoft.com/playwright:v1.55.1-jammy (--network host)
#   4. writes .state/e2e/last-summary.md (+ the HTML report path) and removes its containers.
# It never touches other containers, never prunes.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
E2E="$ROOT/e2e"
PW_IMAGE="mcr.microsoft.com/playwright:v1.55.1-jammy"
K6_IMAGE="grafana/k6:0.55.0"
QA_DB_CONTAINER="${E2E_QA_DB_CONTAINER:-mathclass-qa-db-1}"
PREFIX="${E2E_CONTAINER_PREFIX:-mathclass-e2e}"
NAME="$PREFIX-$$"
BASE_URL="${BASE_URL:-https://localhost:10010}"
TAGS="@smoke,@full,@i18n,@a11y,@deep,@unit"
PROJECT=""
WORKERS="${E2E_WORKERS:-4}"
EXTRA=()

usage() { sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'; }

while [ $# -gt 0 ]; do
  case "$1" in
    qa) shift ;;
    release|--release) echo "ops/e2e.sh: refusing to run against release" >&2; exit 2 ;;
    --tags) TAGS="$2"; shift 2 ;;
    --tags=*) TAGS="${1#--tags=}"; shift ;;
    --project) PROJECT="$2"; shift 2 ;;
    --project=*) PROJECT="${1#--project=}"; shift ;;
    --workers) WORKERS="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    --) shift; EXTRA=("$@"); break ;;
    *) echo "unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

# ---- release guard (the Node guard in e2e/lib/guard.mjs checks again inside the container)
case "$BASE_URL" in
  *:10000|*:10000/*) echo "refusing: $BASE_URL is the release port" >&2; exit 2 ;;
esac
case "$BASE_URL" in
  *jonbul.ddns.net*) case "$BASE_URL" in *:10010*) ;; *) echo "refusing: public host without :10010" >&2; exit 2 ;; esac ;;
esac
case "$QA_DB_CONTAINER" in *release*) echo "refusing: $QA_DB_CONTAINER is a release container" >&2; exit 2 ;; esac

STATE="$ROOT/.state/e2e"
mkdir -p "$STATE"
cleanup() { docker rm -f "$NAME" "$NAME-k6" >/dev/null 2>&1 || true; }
trap cleanup EXIT INT TERM

echo "== target $BASE_URL"
health=$(curl -sk --max-time 5 "$BASE_URL/api/health" || true)
echo "$health" | grep -q '"ok":true' || { echo "QA is not healthy at $BASE_URL/api/health: $health" >&2; exit 1; }
echo "   $health"

pw() { # run a command in the Playwright image, as the host user, with e2e/ mounted
  docker run --rm --name "$NAME" --network host --ipc=host --init \
    --user "$(id -u):$(id -g)" -e HOME=/tmp -e CI= \
    -e BASE_URL="$BASE_URL" -e E2E_RUN_DIR="${RUN_DIR_C:-}" -e E2E_WORKERS="$WORKERS" \
    -e E2E_LOAD_USERS="${E2E_LOAD_USERS:-0}" -e E2E_ADMIN="${E2E_ADMIN:-0}" \
    -v "$E2E:/e2e" -v "$ROOT/frontend/src/i18n:/frontend/src/i18n:ro" -v "$ROOT/frontend/package.json:/frontend/package.json:ro" -w /e2e "$PW_IMAGE" "$@"
}

# ---- dependencies (cached in e2e/node_modules, reinstalled when the lockfile changes)
LOCK_SUM=$(sha1sum "$E2E/package-lock.json" | cut -c1-40)
if [ ! -f "$E2E/node_modules/.lock-sum" ] || [ "$(cat "$E2E/node_modules/.lock-sum")" != "$LOCK_SUM" ]; then
  echo "== npm ci"
  pw npm ci --ignore-scripts --no-audit --no-fund >/dev/null
  echo "$LOCK_SUM" > "$E2E/node_modules/.lock-sum"
fi

case ",$TAGS," in *,@load,*) export E2E_LOAD_USERS="${E2E_LOAD_USERS:-50}" ;; esac

# ---- plan + seed this run's users
T0=$(date +%s)
RUN_DIR_C=$(pw node seed/plan.mjs | tail -1)          # /e2e/.run/<id>
RUN_ID=$(basename "$RUN_DIR_C")
RUN_DIR="$E2E/.run/$RUN_ID"
echo "== run $RUN_ID: seeding QA ($QA_DB_CONTAINER)"
# cleanup first: it would also delete this run's deliberately backdated users
pw node seed/plan.mjs --cleanup-sql --hours 24 > "$RUN_DIR/cleanup.sql"
"$E2E/seed/apply.sh" "$RUN_DIR/cleanup.sql" docker "$QA_DB_CONTAINER" >/dev/null
"$E2E/seed/apply.sh" "$RUN_DIR/seed.sql" docker "$QA_DB_CONTAINER"
# keep only the last 10 run directories (they hold passwords/tokens of short-lived test users)
ls -1dt "$E2E/.run"/*/ 2>/dev/null | tail -n +11 | xargs -r rm -rf

# ---- Playwright
GREP=$(echo "$TAGS" | tr ',' '\n' | grep -v '^@load$' | paste -sd'|' -)
PW_STATUS=0
if [ -n "$GREP" ]; then
  ARGS=(npx playwright test --grep "$GREP")
  [ -n "$PROJECT" ] && ARGS+=(--project "$PROJECT")
  echo "== playwright ${ARGS[*]:3} ${EXTRA[*]:-}"
  pw "${ARGS[@]}" "${EXTRA[@]}" || PW_STATUS=$?
fi

# ---- k6 (@load)
K6_STATUS=0
case ",$TAGS," in
  *,@load,*)
    if [ -f "$E2E/load/run.js" ]; then
      echo "== k6 load test ($K6_IMAGE)"
      mkdir -p "$E2E/load/results"
      docker run --rm --name "$NAME-k6" --network host --user "$(id -u):$(id -g)" \
        -e BASE_URL="$BASE_URL" -e USERS_FILE=/run/users.json -e K6_INSECURE_SKIP_TLS_VERIFY=true \
        -v "$E2E/load:/load" -v "$RUN_DIR/users.json:/run/users.json:ro" -w /load \
        "$K6_IMAGE" run --summary-export /load/results/summary.json /load/run.js || K6_STATUS=$?
    else
      echo "== @load requested but e2e/load/run.js does not exist yet (skipped)"
    fi ;;
esac

# ---- summary
T1=$(date +%s)
pw node ci/summary.mjs --title "MathClass e2e — local QA run $RUN_ID" \
  --json reports/results.json --env reports/env.json --k6 load/results/summary.json \
  --elapsed "$((T1 - T0))" --status "$PW_STATUS" --report "$E2E/reports/html/index.html" > "$STATE/last-summary.md" || true
cat "$STATE/last-summary.md"
echo
echo "summary: $STATE/last-summary.md"
echo "report:  $E2E/reports/html/index.html"
[ "$PW_STATUS" -eq 0 ] && [ "$K6_STATUS" -eq 0 ]
