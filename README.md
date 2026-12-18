# Fail2Play

An isolated SSH arcade honeypot with daily game rotation. The first installed
games are Block-Tarpit, an original terminal falling-block puzzle, and
Rogue Access, an original procedural dungeon game.
A decoy banner presents the puzzle as an interactive shell-access challenge.
No performance, password, session argument, or command can grant shell access.

## Daily game dispatcher

`rotation.conf` lists the installed game IDs in selection order. At each UTC
midnight the next slot becomes available to new sessions; an established
game stays unchanged across midnight. The compiled allowlist rejects unknown
or duplicate IDs. The schedule is embedded during the build; editing it
requires rebuilding once, not restarting the service each day.

The v0.7.0 preview registers `block-tarpit` and `rogue-access`, alternating on
UTC dates. Use `cargo run -- --today` to print the active title, or
`cargo run -- --game rogue-access` for a local test. The SSH wrapper ignores
all remote command arguments, so a client cannot select a different title. See [the implementation roadmap](docs/ROADMAP.md) for the planned
titles, release gates, and dedicated branches.

## Run locally

```sh
cargo test
cargo run --release -- --game block-tarpit
```

The original 9 × 16 well uses only the seven mathematical tetrominoes (I, J, L, O, S, T, Z).
A retro terminal interface displays a live next-piece preview, current points,
the number of cleared lines, and per-shape draw counts. PTY clients get
colored blocks and a stationary screen; scripted clients receive plain ASCII
frames. No external game graphics, fonts, or artwork are used.

Gravity advances every 850 ms, and action redraws are rate-limited to 150 ms.
Keys: A/D move, W rotates, S drops one step, X drops a piece. All games accept individual keys without Enter: the shared executable
automatically switches a Unix PTY into immediate keypress mode, including
direct Docker or Cargo launches. Connect interactively with
`ssh -tt -p 2222 visitor@127.0.0.1`. Q and Ctrl-C close the game cleanly.
Scripted streams remain supported, but a client must allocate a PTY for
interactive single-key input. A failed PTY setup exits explicitly, rather
than silently falling back to canonical input. On exit the original terminal
settings are restored; after a forced kill of a local process, use `stty sane`
if necessary.
The login message says "2000 lines for release". Reaching that goal completes
and closes the decoy session; it does not grant a real shell. There is no fixed
gameplay deadline: play also ends on overflow, disconnect, explicit exit, or
failure to consume output. The bounded input and output queues prevent
unbounded buffering. Input is rate-limited and gravity is independent of input.

## Rogue Access — Tactical Expedition

Explore 13 procedural sectors across five depths. Entry and stairs vary
between rooms, and randomized room connections provide different routes.
Beat a Warden in each depth's final sector, avoid ranged sentinels and
telegraphed attacks, manage food, and carry a limited inventory. Equipment
changes damage, defense and resource costs. Collect defeated enemies'
remains to offer at altars for healing, tempering or a ward.

| Key | Action |
| --- | --- |
| H J K L / W A S D | Cardinal movement |
| Y U B N | Diagonal movement |
| . | Wait |
| > | Descend while on unlocked stairs |
| G | Pick up loot |
| I | Open inventory; select a slot to use / equip |
| X (inventory) | Toggle drop mode |
| V (altar) | Choose an offering |
| Q | Quit |

See [Rogue Access's expedition rules](docs/ROGUE-ACCESS.md) for gear, scoring
and progression. Completing the fictional archive closes the decoy session;
it cannot grant actual system access. The existing leaderboard is preserved.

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

## Block-Tarpit challenger duels: ADH-D-DoS

Start the container, then open two independent interactive SSH sessions:

```sh
ssh -t -p 2222 visitor@127.0.0.1
```

When two unpaired sessions are present, they are paired automatically. Both
see a two-second **A new challenger has arrived** introduction; gravity and
movement pause until the introduction finishes. The message alternates
normal and inverted terminal highlighting, rather than using a fast strobe.
The duel view shows the local and challenger pits in real time.
Multiline garbage attacks are called **ADH-D-DoS**, "a denial of service
aimed at the other well." This is a game mechanic, not actual network
denial-of-service activity.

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
copied. [Preview all ten formations](docs/GARBAGE-FORMATIONS.md). The first nine formations use 2–4 rows with sparse, supported columns and open
channels; formation 10 is a taller seven-row stepped tower. Formation 10 is eligible **only** when exactly one or two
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

`./highscores.sh` shows the top 100 records **per game** to the operator.
Use `./highscores.sh rogue-access` or `./highscores.sh block-tarpit` to filter.
The startup schema adds a separate game_high_score table without modifying the
legacy high_score table. IPs are never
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

## Migrating from Block-Tarpit v0.5.0

Before updating the old checkout, run `docker compose down` **without**
`-v` to stop its old service and keep high scores. The new Compose project
and service are named `fail2play`. The default high-score volume is
explicitly named `block-tarpit_high-scores`, preserving a default deployment
from the old directory. If you used a custom Compose project/volume name,
set `FAIL2PLAY_SCORE_VOLUME` to that existing volume before starting.
Check with `docker volume ls` and back up the volume before migration.

Then apply the update, optionally rename the checkout directory, and run
`./start.sh`. Recreation ends active games, recreates ephemeral matches, and
generates a new decoy host key: verify the new fingerprint independently.
The preserved `block-tarpit` branch contains the old standalone project.

## Validation

CI builds the Rust engine, runs its unit tests, starts the isolated SSH
container, and asserts that a remote command only enters the puzzle instead
of executing a shell. It checks that a high-score row was persisted.
This prototype has not been established as a hardened production honeypot.
