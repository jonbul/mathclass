#!/usr/bin/env bash
# Pipe an e2e SQL file into the TEST database's psql.
#   seed/apply.sh <file.sql> docker <container>        e.g. docker mathclass-qa-db-1 (local QA)
#   seed/apply.sh <file.sql> compose <compose args…>   e.g. compose -p mc22ci -f a.yml -f b.yml
# The SQL only touches users named e2e<runid>_* (see seed/plan.mjs). Never point this at release.
set -euo pipefail
FILE="${1:?sql file}"; MODE="${2:?docker|compose}"; shift 2
PSQL=(psql -X -q -v ON_ERROR_STOP=1 -U mathclass -d mathclass -tA)
case "$MODE" in
  docker)
    C="${1:?container}"
    case "$C" in *release*) echo "refusing: $C looks like the release database" >&2; exit 2 ;; esac
    docker exec -i "$C" "${PSQL[@]}" < "$FILE" ;;
  compose)
    for a in "$@"; do case "$a" in *release*) echo "refusing: compose args mention release" >&2; exit 2 ;; esac; done
    docker compose "$@" exec -T db "${PSQL[@]}" < "$FILE" ;;
  *) echo "unknown mode $MODE" >&2; exit 2 ;;
esac
