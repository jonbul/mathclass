#!/bin/sh
# Deletes the database backups before they turn 30 days old (cycle 57: the privacy note promises it, as they
# hold deleted accounts too). Run daily by jonbul's crontab; only touches *.dump in .state/backups.
DIR="$(cd "$(dirname "$0")/.." && pwd)/.state/backups"
[ -d "$DIR" ] || exit 0
find "$DIR" -maxdepth 1 -type f -name '*.dump' -mtime +28 -print -delete
