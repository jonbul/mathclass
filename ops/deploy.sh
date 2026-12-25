#!/usr/bin/env bash
# Usage: ops/deploy.sh qa|release
#   qa      — builds the current working tree (whatever branch is checked out) on ports 10010-10012
#   release — builds a clean checkout of origin/main (worktree .state/release-src) on ports 10000-10002
#             (FORCE_LIVE=1 ops/deploy.sh release: don't wait for the live matches being played)
# Release is only rebuilt after QA passes; builds happen before containers are swapped,
# so production is down only for the few seconds of `up -d`.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ENV_NAME="${1:-}"
case "$ENV_NAME" in
  qa)      SRC="$ROOT"; PROJECT=mathclass-qa;      PORT=10010 ;;
  release) SRC="$ROOT/.state/release-src"; PROJECT=mathclass-release; PORT=10000
           git -C "$ROOT" fetch -q origin main 2>/dev/null || true
           if [ ! -d "$SRC" ]; then git -C "$ROOT" worktree add -q --detach "$SRC" main; fi
           REF=main; git -C "$ROOT" rev-parse -q --verify origin/main >/dev/null && REF=origin/main
           git -C "$SRC" checkout -q --detach "$REF" ;;
  *) echo "usage: $0 qa|release" >&2; exit 1 ;;
esac

ENV_FILE="$ROOT/.state/$ENV_NAME.env"
[ -f "$ENV_FILE" ] || { echo "missing $ENV_FILE" >&2; exit 1; }

export APP_VERSION="$(git -C "$SRC" rev-parse --short HEAD 2>/dev/null || echo dev)$( [ "$ENV_NAME" = qa ] && [ -n "$(git -C "$SRC" status --porcelain 2>/dev/null)" ] && echo -dirty || true)"
COMPOSE=(docker compose -p "$PROJECT" -f "$SRC/deploy/docker-compose.yml" --env-file "$ENV_FILE")

echo "== building $PROJECT ($APP_VERSION)"
# Newest base images and system packages (cycle 50). Docker Hub may refuse (download limit, no
# network): then the base images already here are used; the system packages are updated anyway.
BUILD_ARGS=(--build-arg "SECURITY_WEEK=$(date +%G-%V)")
"${COMPOSE[@]}" build --pull "${BUILD_ARGS[@]}" || {
  echo "WARNING: build with the newest base images failed; trying with the local ones" >&2
  "${COMPOSE[@]}" build "${BUILD_ARGS[@]}"
}

# Live matches (cycle 51) are in the API's memory: replacing it would cut them short. Wait until
# nobody is playing, then give up. FORCE_LIVE=1 skips it; an API without the field has no matches.
live_matches() {
  local n
  n=$(curl -sk --max-time 5 "https://localhost:$PORT/api/health" \
    | grep -o '"live_matches":[0-9]*' | grep -o '[0-9]*$') || true
  echo "${n:-0}"
}
if [ "$ENV_NAME" = release ] && [ "${FORCE_LIVE:-}" != 1 ]; then
  LIVE_WAIT_END=$((SECONDS + ${LIVE_WAIT_SECS:-900}))
  while n=$(live_matches); [ "$n" -gt 0 ]; do
    if [ "$SECONDS" -ge "$LIVE_WAIT_END" ]; then
      echo "ERROR: $n live match(es) still being played; nothing was replaced. Try again later, or FORCE_LIVE=1 to cut them." >&2
      exit 1
    fi
    echo "== waiting: $n live match(es) being played"
    sleep 15
  done
fi

echo "== starting $PROJECT"
"${COMPOSE[@]}" up -d --remove-orphans

echo "== health check https://localhost:$PORT/api/health"
for i in $(seq 1 60); do
  if out=$(curl -sk --max-time 2 "https://localhost:$PORT/api/health") && echo "$out" | grep -q '"ok":true'; then
    echo "OK $out"; exit 0
  fi
  sleep 2
done
echo "ERROR: $PROJECT not healthy" >&2
"${COMPOSE[@]}" logs --tail 40 >&2
exit 1
