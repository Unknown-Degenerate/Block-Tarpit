# Fail2Play

An isolated SSH arcade honeypot with daily game rotation. The first installed
games are Block-Tarpit, an original terminal falling-block puzzle, and
Rogue Access, an original procedural dungeon game.
A decoy banner presents the puzzle as an interactive shell-access challenge.
No performance, password, session argument, or command can grant shell access.

## Development catalogue

Main is the historical integrated v0.7.0 dispatcher; development previews
have their own branches and are not implied to be installed on main.

| Game | Development branch | Preview feature |
|---|---|---|
| Block-Tarpit | [games/block-tarpit](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/block-tarpit) | Duels, bots, superhuman-play protection, exact-height cascade specials |
| Rogue Access | [games/rogue-access](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/rogue-access) | Tactical procedural dungeon |
| The Counter | [games/the-counter](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/the-counter) | Persistent cooperative crates |
| The Depths | [games/the-depths](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/the-depths) | Shared roguelike, inventory and pets |
| NetHack | [games/nethack](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/nethack) | Isolated upstream terminal adapter |
| Packet Paddle | [games/packet-paddle](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/packet-paddle) | Solo and multiplayer paddle arena |
| Brute Force Bricks | [games/brute-force-bricks](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/brute-force-bricks) | Brick-breaking arcade |
| Packet Crossing | [games/packet-crossing](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/packet-crossing) | 36 traffic/water crossings |
| Port Invaders | [games/port-invaders](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/port-invaders) | 18-wave formation shooter, destructible shields and laser recharge |

Brogue CE and Angband are planned. Merge individual games into main only
after their release checks pass.

## Low CPU usage

Benchmarks of v0.14.0 on a 22-logical-CPU host with 32 simultaneous bots per game:

| Game | Average host CPU |
|---|---:|
| Block-Tarpit | 0.31% |
| The Counter | 0.37% |
| Packet Paddle | 0.37% |
| Brute Force Bricks | 0.19% |

All 28 benchmarks passed without worker errors. Even the highest workload
consumed less than 3.8% of the container's allocated CPU budget.
Measurements exclude SSH transport and high-score writes.

## Block-Tarpit development preview

The [Block-Tarpit development branch](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/block-tarpit)
adds local bot opponents, operator bot-versus-bot exhibitions and
superhuman-play protection with escalating defensive challenges and a
master opponent. Human duels are never interrupted by the protection.
These features are development previews, not part of the stable v0.7.0
dispatcher on main. See the branch README for the spectator command.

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

## Rogue Access — original dungeon challenge

Navigate a small, procedurally generated dungeon and descend through five
floors to recover its fictional archive. Every floor is connected by a
guaranteed room-and-corridor backbone. Discover rooms, collect data tokens,
defeat sentinels, manage food and recover health. No external engine or
commercial assets are used. The game is turn-based and has no fixed deadline;
quit/disconnect normally at any point. Completing the archive closes the
decoy session and cannot authorize actual access.

| Key | Action |
| --- | --- |
| H J K L / W A S D | Cardinal movement |
| Y U B N | Diagonal movement |
| . | Wait |
| > | Descend, while standing on stairs |
| Q | Quit |

Tokens award 10 points, sentinel defeats 20, completed depths 100, and
recovering the archive 500. The score is derived from events. Rogue Access
has an independent leaderboard recording maximum score, corresponding depth,
duration and outcome; no source IP is shown in the game.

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
