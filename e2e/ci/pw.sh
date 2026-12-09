#!/usr/bin/env bash
# Run a command in the Playwright image (same Node 22.11 + browsers as ops/e2e.sh), with e2e/
# mounted, host network and the caller's uid. Used by .github/workflows/e2e.yml.
#   e2e/ci/pw.sh npx playwright test --project chromium
# Passes through BASE_URL, CI, E2E_* env vars (E2E_RUN_DIR is a container path: /e2e/.run/<id>).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
IMAGE="${PW_IMAGE:-mcr.microsoft.com/playwright:v1.49.0-jammy}"
ENVS=()
for v in BASE_URL CI E2E_RUN_DIR E2E_REPORT_DIR E2E_ADMIN E2E_WORKERS E2E_LOAD_USERS E2E_RETRIES GITHUB_ACTIONS; do
  [ -n "${!v:-}" ] && ENVS+=(-e "$v=${!v}")
done
exec docker run --rm --network host --ipc=host --init --user "$(id -u):$(id -g)" -e HOME=/tmp \
  "${ENVS[@]}" -v "$ROOT/e2e:/e2e" -v "$ROOT/frontend/src/i18n:/frontend/src/i18n:ro" \
  -v "$ROOT/frontend/package.json:/frontend/package.json:ro" -w /e2e "$IMAGE" "$@"
