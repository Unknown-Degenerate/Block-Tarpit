#!/bin/sh
# Ignore all SSH-supplied arguments; this is the account's only executable shell.
exec timeout --signal=TERM --kill-after=2s 185s /usr/local/bin/block-tarpit
