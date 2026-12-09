#!/usr/bin/env bash
# Stop and remove a stack started by e2e/ci/up.sh (containers, network, its db volume).
#   e2e/ci/down.sh <compose-project>
set -euo pipefail
PROJECT="${1:?compose project}"
case "$PROJECT" in mathclass-release*|mathclass-qa*) echo "refusing to touch $PROJECT" >&2; exit 2 ;; esac
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
STATE="${E2E_CI_DIR:-$ROOT/e2e/.ci/$PROJECT}"
[ -f "$STATE/ci.env" ] || { echo "no state for $PROJECT in $STATE" >&2; exit 1; }
docker compose -p "$PROJECT" -f "$ROOT/deploy/docker-compose.yml" -f "$ROOT/e2e/ci/docker-compose.ci.yml" \
  --env-file "$STATE/ci.env" down -v --remove-orphans
rm -rf "$STATE"
