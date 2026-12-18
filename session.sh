#!/bin/sh
# Ignore all SSH-supplied arguments; this is the account's only executable shell.
export TARPIT_SCORE_DB=/data/highscores.sqlite3
export TARPIT_MATCH_DB=/run/tarpit/matches.sqlite3

# SSH allocates a PTY for interactive sessions. Switch off line buffering and
# local echo while leaving signal processing (including Ctrl-C) enabled.
# Non-PTY clients retain their normal stream input and scripted operation.
if [ -t 0 ]; then
    saved="$(stty -g <&0 2>/dev/null)" || saved=""
    if [ -n "$saved" ]; then
        trap 'stty "$saved" <&0 2>/dev/null || true' 0
        if stty -icanon -echo min 1 time 0 <&0; then
            /usr/local/bin/block-tarpit
            exit $?
        fi
    fi
fi

exec /usr/local/bin/block-tarpit
