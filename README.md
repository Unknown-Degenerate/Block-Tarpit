# Block Tarpit — historical v0.5.0 snapshot

**Archived code branch.** This intentionally preserves the original
9 × 16 v0.5.0 implementation; it is not the current Block-Tarpit game.
For the 10 × 20 well, multiplayer, local bots, superhuman-play protection
and quad-triggered cascades, see the active
[games/block-tarpit branch](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/block-tarpit).

An isolated SSH honeypot for an original terminal falling-block puzzle.
A decoy banner presents the puzzle as an interactive shell-access challenge.
No performance, password, session argument, or command can grant shell access.

## Run locally

```sh
cargo test
cargo run --release
```

The original 9 × 16 well uses only the seven mathematical tetrominoes (I, J, L, O, S, T, Z).
A retro terminal interface displays a live next-piece preview, current points,
the number of cleared lines, and per-shape draw counts. PTY clients get
colored blocks and a stationary screen; scripted clients receive plain ASCII
frames. No external game graphics, fonts, or artwork are used.

Gravity advances every 850 ms, and action redraws are rate-limited to 150 ms.
Keys: A/D move, W rotates, S drops one step, X drops a piece. Interactive SSH
sessions accept individual key presses without Enter; use a PTY (`ssh -t`).
The optional local `cargo run` mode may still require Enter depending on your
terminal. Q remains an exit key (not shown on the gameplay prompt), and Ctrl-C
or the standard SSH disconnect sequence are also available.
The login message says "2000 lines for release". Reaching that goal completes
and closes the decoy session; it does not grant a real shell. There is no fixed
gameplay deadline: play also ends on overflow, disconnect, explicit exit, or
failure to consume output. The bounded input and output queues prevent
unbounded buffering. Input is rate-limited and gravity is independent of input.

## Isolated container

```sh
./start.sh
ssh -t -p 2222 visitor@127.0.0.1
./highscores.sh
docker compose logs -f
docker compose down
```

`start.sh` sets a CPU quota of 10% of the online logical processors. For
example, on an eight-CPU host the shared quota is 0.8 CPUs. The cap applies to
**the entire single container**, including every SSH session, and throttles work
at saturation rather than terminating every active game. Direct
`docker compose up -d --build` uses a more conservative default of 0.10 CPU.
Do not scale the service to multiple containers without a shared parent cgroup
or another budget mechanism: each replica would otherwise have its own cap.

The demonstration account is intentionally empty-password, and only exists inside
the decoy container. The server accepts only this account and invokes only the
game; its login shell is a fixed game wrapper. No forwarding, host mounts, real
credentials, or privileged container access is needed. A dedicated named volume
contains only high-score data.

**The default binding is localhost only.** Do not use the decoy as real SSH
authentication. Test in a dedicated lab before routing traffic from a network
you administer. Never deploy this on the existing legitimate SSH port. Keep real
SSH keys and services separate. A remote client can disconnect whenever it wants.
The container is bounded, not a mechanism to force someone to stay connected.

The host key is temporary and changes on container recreation. The server logs
connection events to Docker. Passwords are not recorded.

## Challenger duels

Start the container, then open two independent interactive SSH sessions:

```sh
ssh -t -p 2222 visitor@127.0.0.1
```

When two unpaired sessions are present, they are paired automatically. Both
see a two-second **A new challenger has arrived** introduction; gravity and
movement pause until the introduction finishes. The message alternates
normal and inverted terminal highlighting, rather than using a fast strobe.
The duel view shows the local and challenger pits in real time.

| Rows cleared by one piece | Garbage rows sent to rival |
| ---: | ---: |
| 1 | 0 |
| 2 | 1 |
| 3 | 2 |
| 4 | One randomly selected original garbage formation |

Ordinary garbage rows contain one randomly positioned empty cell. A four-line
clear instead sends one of ten original fixed formations, inspired by the
idea of rotating two-player starting layouts described on
[TetrisWiki](https://tetris.wiki/Tetris_Plus); none of those game levels are
copied. [Preview all ten formations](docs/GARBAGE-FORMATIONS.md). The first nine formations use 3–4 rows; formation 10 is a taller
seven-row ridge. Formation 10 is eligible **only** when exactly one or two
settled rows in the receiving pit contain pieces. An empty pit, or a pit
with three or more occupied rows, receives only formations 1–9. Selection
is randomized and occurs on the actual receiving board after ordinary
garbage; the falling piece does not count. Garbage raises the stack and
can cause a top-out. Points from line clears and piece
placements during an active duel earn a 2× multiplier; prior solo points are
not retroactively changed. Both players can continue toward the 2,000-line
challenge. A defeated or disconnected opponent leaves the remaining player
in solo play; another unpaired session can join later. With 4 connections,
two independent matches can run. An odd extra player waits while playing solo.

A container-local SQLite match registry exchanges board snapshots and
garbage every 250 ms. It is separate from the persistent high-score database,
uses bounded queues (32 ordinary rows and four formation events per player),
and clears disconnected or stale matches (15-second
heartbeat timeout for abrupt exits). Protocol transactions are parameterized
and do not include IP addresses or credentials. The container's existing
global CPU, memory and process caps apply to all matches. It remains a decoy,
not shell authentication, and players can disconnect normally.

## SSH deployment guides

- [Key-only real SSH and separate non-management decoy ingress](docs/SSH-KEYS-ONLY.md)
  — recommended. Keep a private management endpoint; route only authorized
  decoy-facing ingress to the container.
- [Three password failures and subsequent connection routing](docs/SSH-THREE-FAILURES.md)
  — optional IPv4 lab example using a disposable authentication listener,
  Fail2Ban and a scoped nftables rule. It never transfers an already negotiated
  SSH session or reuses real host keys. Do not enable passwords on the real
  administrative endpoint.

The optional environment variables `TARPIT_BIND_ADDRESS` and
`TARPIT_HOST_PORT` configure the published IPv4 address and host port.
Defaults remain 127.0.0.1 and 2222. See the guides before changing them.

## High scores

The base score is derived as 100 points per cleared row plus five points per placed
piece. Events earned during an active duel award double those values. One database row per observed source IP contains the maximum score and
the duration of that same run. Ties prefer the longer duration. Checkpoints
are attempted every 30 seconds and on normal completion or output failure.

`./highscores.sh` shows the top 100 records to the operator. IPs are never
displayed to remote players. The database retains the top 10,000 IP records
to bound storage; it survives container recreation unless its named volume is
deleted. Abrupt kills can lose the most recent checkpoint; proxies or NAT may
cause SSH to report the intermediary IP rather than the original client IP.

Source IPs are operationally sensitive: use this on authorized networks, keep
the leaderboard private, and do not publish or repurpose the IP addresses.

## Optional Russian MIDI

The public-domain Tchaikovsky MIDI is bundled in assets/ with its [source and licensing](assets/SOUNDTRACK.md).
For local playback during a test session, install TiMidity++ and use:

```sh
./play-with-midi.sh
```

Normal remote SSH clients do not receive audio. This optional local launcher
does not consume resources in the honeypot container.

## Updating from v0.4.0

Rebuild the service via `./start.sh` after applying the source update.
Container recreation ends active games and recreates the ephemeral match
registry (with the new formation-event column). Persisted high scores
are unchanged; do not use `docker compose down -v`. Verify the decoy's
new host fingerprint independently on recreation.

## Validation

CI builds the Rust engine, runs its unit tests, starts the isolated SSH
container, and asserts that a remote command only enters the puzzle instead
of executing a shell. It checks that a high-score row was persisted.
This prototype has not been established as a hardened production honeypot.
