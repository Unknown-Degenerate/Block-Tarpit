#!/bin/sh
# Optional operator-controlled local audio. An SSH server cannot render MIDI
# through a normal remote terminal. Requires a user-supplied local MIDI and
# TiMidity++ (or another MIDI player). Never plays audio on the decoy host.
set -eu
if [ "$#" -eq 0 ]; then
    track="$(cd "$(dirname "$0")" && pwd)/assets/march-of-the-wooden-soldiers.mid"
else
    case "$1" in /*) track="$1";; *) track="$(pwd)/$1";; esac
    shift
fi
[ -f "$track" ] || { echo "MIDI file not found: $track" >&2; exit 2; }
command -v timidity >/dev/null 2>&1 || { echo 'Install TiMidity++ first.' >&2; exit 1; }
timidity -idl "$track" >/dev/null 2>&1 &
audio_pid=$!
trap 'kill "$audio_pid" 2>/dev/null || true' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
if [ "$#" -eq 0 ]; then
    ssh -p 2222 visitor@127.0.0.1
else
    ssh "$@"
fi
