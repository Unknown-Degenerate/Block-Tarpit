#!/bin/sh
set -eu
cd "$(dirname "$0")"
git rev-parse --verify main >/dev/null
for id in block-tarpit rogue-access the-counter the-depths nethack packet-paddle brute-force-bricks packet-crossing port-invaders brogue-ce angband; do
    branch="games/$id"
    if git show-ref --verify --quiet "refs/heads/$branch"; then
        printf 'Preserving existing %s\n' "$branch"
    else
        git branch "$branch" main
        printf 'Created %s\n' "$branch"
    fi
done
