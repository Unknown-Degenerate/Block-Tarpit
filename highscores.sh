#!/bin/sh
set -eu
cd "$(dirname "$0")"
exec docker compose exec -T block-tarpit sqlite3 -header -column /data/highscores.sqlite3 'SELECT source_ip, score AS max_score, duration_seconds, datetime(updated_at, "unixepoch") AS updated_utc FROM high_score ORDER BY score DESC, duration_seconds DESC LIMIT 100;'
