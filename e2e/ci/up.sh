#!/usr/bin/env bash
# Start a throwaway MathClass stack for e2e (CI, or locally for testing the CI setup).
#   e2e/ci/up.sh <compose-project> <web-port> [--build]
# Writes <state>/ (default e2e/.ci/<project>): self-signed cert, random DB password env file,
# a writable claude-state dir (seeded with e2e/ci/claude-state/*.json). Prints nothing secret.
# Tear down with e2e/ci/down.sh <project>.
set -euo pipefail
PROJECT="${1:?compose project}"; WEB_PORT="${2:?web port}"; BUILD="${3:-}"
case "$PROJECT" in mathclass-release*|mathclass-qa*) echo "refusing to touch $PROJECT" >&2; exit 2 ;; esac
case "$WEB_PORT" in 10000|10001|10002|10010|10011|10012) echo "port $WEB_PORT belongs to release/QA" >&2; exit 2 ;; esac
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
STATE="${E2E_CI_DIR:-$ROOT/e2e/.ci/$PROJECT}"
mkdir -p "$STATE/ssl" "$STATE/claude-state"
chmod 777 "$STATE/claude-state"   # the api runs as uid 1000
# fixture status/plans/history for the /claude page tests (admin-only, CI); never overwrite
for f in "$ROOT"/e2e/ci/claude-state/*.json; do
  [ -e "$STATE/claude-state/$(basename "$f")" ] || cp "$f" "$STATE/claude-state/"
done
if [ ! -f "$STATE/ssl/fullchain.pem" ]; then
  openssl req -x509 -newkey rsa:2048 -nodes -days 2 -subj "/CN=localhost" \
    -addext "subjectAltName=DNS:localhost,IP:127.0.0.1" \
    -keyout "$STATE/ssl/privkey.pem" -out "$STATE/ssl/fullchain.pem" 2>/dev/null
  chmod 644 "$STATE/ssl/privkey.pem" "$STATE/ssl/fullchain.pem"
fi
if [ ! -f "$STATE/ci.env" ]; then
  umask 077
  cat > "$STATE/ci.env" <<ENV
DB_PASSWORD=$(openssl rand -hex 24)
WEB_PORT=$WEB_PORT
API_PORT=$((WEB_PORT + 1))
DB_PORT=$((WEB_PORT + 2))
SSL_DIR=$STATE/ssl
CLAUDE_STATE_HOST_DIR=$STATE/claude-state
APP_VERSION=${APP_VERSION:-ci}
ENV
fi
COMPOSE=(docker compose -p "$PROJECT" -f "$ROOT/deploy/docker-compose.yml" -f "$ROOT/e2e/ci/docker-compose.ci.yml" --env-file "$STATE/ci.env")
if [ "$BUILD" = "--build" ]; then "${COMPOSE[@]}" build; fi
"${COMPOSE[@]}" up -d --no-build
echo "== waiting for https://localhost:$WEB_PORT/api/health"
for _ in $(seq 1 90); do
  if curl -sk --max-time 2 "https://localhost:$WEB_PORT/api/health" | grep -q '"ok":true'; then
    echo "stack $PROJECT healthy on https://localhost:$WEB_PORT"; exit 0
  fi
  sleep 2
done
"${COMPOSE[@]}" logs --tail 60 >&2
exit 1
