#!/bin/sh
set -eu
install -d -m 0755 /run/sshd
if [ ! -f /run/sshd/host_ed25519_key ]; then
    ssh-keygen -q -t ed25519 -N '' -f /run/sshd/host_ed25519_key
fi
/usr/sbin/sshd -t
exec /usr/sbin/sshd -D -e
