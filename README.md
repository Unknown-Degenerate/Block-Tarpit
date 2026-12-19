# Rogue Access

An isolated SSH arcade honeypot with daily game rotation. The first installed
games are Block-Tarpit, an original terminal falling-block puzzle, and
Rogue Access, an original procedural dungeon game. The v0.9.1 development
branch adds [The Counter](src/games/the_counter/README.md), an original
shared persistent crate-pushing campaign with 474 original levels, pending release validation.
Block-Tarpit begins directly with the single title `ACCESS VERIFICATION`,
which stays the same throughout solo and multiplayer sessions.
No performance, password, session argument, or command can grant shell access.

## Mandatory immediate keypress input

**Every game must react to a single keypress without requiring Enter.**
This applies to movement, combat, rotation, inventory, menu selections and
quitting, whether playing locally or through an SSH PTY.

The shared Rust implementation in [src/terminal.rs](src/terminal.rs) uses
Unix termios to disable canonical (line-buffered) input and echo, sets
`VMIN=1` and `VTIME=0`, and reads one byte at a time. Software flow control
and terminal-generated interrupt signals are disabled so Ctrl-C can be handled
as a normal quit action. [session.sh](session.sh) configures the SSH PTY too.
Every built-in game uses the same terminal I/O layer, with bounded input
and output queues and action rate limits.

- Allocate a PTY with `ssh -tt -p 2222 visitor@127.0.0.1`.
- Direct Cargo and interactive Docker launches configure their own PTY.
  No manual `stty` command is required.
- Held keys repeat according to the client's terminal keyboard-repeat settings;
  SSH terminal input does not provide portable key-release events.
- Q and Ctrl-C close the current game cleanly. Normal exits restore the
  original terminal settings. If a local process is forcibly killed, run
  `stty sane` if needed.
- PTY setup failures are explicit errors, not a fallback to Enter-buffered
  input. Scripted non-PTY byte streams still work. Native interactive
  execution on non-Unix systems is not implemented; use an SSH client to
  the Linux service.

Test the common input contract locally:

```sh
cargo build --release
python3 tests/test_live_keypress.py
```

This real-PTY test sends a single action byte to each game, checks that its
state changes without a newline, then sends Ctrl-C and verifies terminal
restoration. For the SSH equivalent, test the currently scheduled game:

```sh
cargo run --quiet -- --today
python3 tests/test_live_keypress.py --ssh rogue-access
# Use --ssh block-tarpit when Block-Tarpit is scheduled.
```

The SSH test targets the disposable localhost test service on port 2222.
CI tests each compiled game independently with temporary single-game schedules.
**Passing both the direct and SSH keypress tests is a release gate for every
new game.** Never introduce a line-oriented input loop.

## Daily game dispatcher

`rotation.conf` lists the installed game IDs in selection order. At each UTC
midnight the next slot becomes available to new sessions; an established
game stays unchanged across midnight. The compiled allowlist rejects unknown
or duplicate IDs. The schedule is embedded during the build; editing it
requires rebuilding once, not restarting the service each day.

The v0.7.4 preview registers `block-tarpit` and `rogue-access`. For
the vanish-zone playtest, `rotation.conf` is temporarily pinned to
`block-tarpit`, so every new SSH connection starts Block-Tarpit on every
date. Use `cargo run -- --today` to print the active title, or
`cargo run -- --game rogue-access` for a local test of the other game.

To restore alternating daily games, uncomment `rogue-access` in
`rotation.conf` and run `./start.sh` to rebuild/recreate the container. The SSH wrapper ignores
all remote command arguments, so a client cannot select a different title. See [the implementation roadmap](docs/ROADMAP.md) for the planned
titles, release gates, and dedicated branches.

## Run locally

```sh
cargo test
cargo run --release -- --game block-tarpit
```

The well is 10 columns × 20 stored rows, with 16 visible rows and four
hidden rows above them (the vanish zone). Both duel wells display only the
visible portion. New pieces spawn with their lowest cells visible;
partial locks and garbage can occupy the hidden buffer, and line clears
reveal stored blocks. Game over occurs on blocked spawn, fully hidden lock,
or overflow beyond the buffer. The game uses only the seven mathematical
tetrominoes (I, J, L, O, S, T, Z).
A retro terminal interface displays a live next-piece preview, current points,
the number of cleared lines, and per-shape draw counts. PTY clients get
colored blocks and a stationary screen; scripted clients receive plain ASCII
frames. No external game graphics, fonts, or artwork are used.

Gravity advances every 850 ms, and action redraws are rate-limited to 150 ms.
Keys: A/D move, W rotates, S drops one step, X drops a piece. No Enter is required.
See the [Block-Tarpit README](src/games/block_tarpit/README.md) for controls,
scoring, multiplayer and all ten garbage diagrams.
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

See [Rogue Access's expedition rules](src/games/rogue_access/README.md) for gear, scoring
and progression. Completing the fictional archive closes the decoy session;
it cannot grant actual system access. The existing leaderboard is preserved.

## The Counter — shared campaign (v0.9.1 preview)

Push crates onto targets in 474 original levels with up to eight concurrent
players. WASD/HJKL move and push, R resets the shared room
(with a global 45-second cooldown), and Q/Ctrl-C disconnects. Moves are
validated atomically in SQLite; unsolved progress survives all clients leaving.
The campaign mixes each original collection in progressively numbered batches
of ten, shuffled once and saved in the room database. Completing a level
advances all players atomically. Completing the final
level ends participating sessions; the next login starts a fresh campaign. The new adapter is available for local tests with
`cargo run --release -- --game the-counter` but is not in the default rotation.
See [its README](src/games/the_counter/README.md) for controls, score rules,
database details, and the isolated four-player validation procedure.

## Isolated container

```sh
./start.sh
ssh -tt -p 2222 visitor@127.0.0.1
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

When Block-Tarpit is the scheduled game, start the container and open two
independent interactive SSH sessions:

```sh
ssh -tt -p 2222 visitor@127.0.0.1
```

When two unpaired sessions are present, they are paired automatically. Both
see a two-second **A new challenger has arrived** introduction; gravity and
movement pause until the introduction finishes. The message alternates
normal and inverted terminal highlighting, rather than using a fast strobe.
The duel view shows the local and challenger pits in real time.
Multiline garbage attacks are called **ADH-D-DoS**, "a denial of service
aimed at the other well." This is a game mechanic, not actual network
denial-of-service activity.

| Rows cleared by one piece | Garbage sent to rival |
| ---: | --- |
| 1 | None |
| 2 | 1 ordinary row |
| 3 | 2 ordinary rows |
| 4 (first three quads per cycle) | 3 ordinary rows |
| 4 (every fourth quad) | 1 special formation |

Each player counts quad clears independently during an active duel; a new
opponent resets the counter. Solo clears and other sizes of line clear do
not advance it. After the fourth quad the cycle repeats.

Ordinary garbage rows contain one random hole. Every fourth quad instead
sends one of the [ten supplied formations](src/games/block_tarpit/README.md#quad-clear-garbage-formations).
Formation 10 is eight rows tall and eligible **only** when exactly one or two
settled rows in the receiving pit contain pieces. The receiver selects a
random eligible formation excluding the last special formation it received
during its run, so consecutive identical layouts are impossible. Selection
uses the actual receiving board after ordinary garbage; the active piece
does not count. Garbage raises the stack and can cause a top-out.
Points from line clears and piece placements during an active duel earn a 2× multiplier; prior solo points are
not retroactively changed. Both players can continue toward the 2,000-line
challenge. A defeated or disconnected opponent leaves the remaining player
in solo play; another unpaired session can join later. With 4 connections,
two independent matches can run. An odd extra player waits while playing solo.

A container-local SQLite match registry exchanges 200-cell board snapshots
(including the vanish zone) and garbage every 250 ms. v0.7.4 requires
container rebuild/recreation from the old 160-cell schema. The transient registry is on tmpfs and is
recreated; do not delete the persistent high-score volume. The registry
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

## Development status and unfinished work

The v0.7.4 preview contains the daily dispatcher, Block-Tarpit (including
ADH-D-DoS duels), Rogue Access, and the shared keypress implementation.
The v0.9.1 development branch implements The Counter on top of that preview.
Stable integration and rotation changes remain gated on validation.

### Validation checklist

- [x] Offline score-schema compatibility, matchmaking SQL, game registration,
  rotation, shape/garbage rules, Rogue Access source-contract checks and PTY
  wrapper tests.
- [x] CPU-quota formatting tested with a simulated 22-CPU host in the C
  locale. Portuguese-locale coverage requires that locale to be installed.
- [x] v0.7.2 Rust compilation, unit tests and live SSH single-key tests
  passed for both games (operator report, 2026-12-18).
- [x] v0.7.3 Rust compilation and unit tests passed (operator report,
  2026-12-18).
- [ ] Build v0.7.4 and run Rust tests for the vanish zone, hidden locks,
  spawn collision, overflow, snapshot size and visible-only rendering.
- [ ] Test Block-Tarpit through SSH using the pinned configuration, then
  restore the two-title rotation after the playtest.
- [ ] Repeat both games' live SSH keypress tests in the rebuilt container.
- [ ] Run the compiled direct-terminal PTY regression test for both games
  (not separately reported). Check held keys, latency, terminal sizes,
  keypad input and common SSH clients.
- [ ] Exercise death, completion, Q, Ctrl-C, EOF, abrupt disconnect, terminal
  restoration, input floods and a slow/non-reading client.
- [ ] Verify actual UTC midnight rollover and that ongoing sessions retain
  their original game. Check live score persistence across restarts.
- [ ] Play Block-Tarpit with two, three and four simultaneous sessions;
  check pairing, fourth-quad cadence, nonrepeating formations, score multipliers,
  top-outs and stale-session cleanup.
  See the [Block-Tarpit validation checklist](src/games/block_tarpit/README.md#validation-status--v074-preview).
- [ ] Complete the [Rogue Access gameplay test checklist](src/games/rogue_access/README.md#still-to-test).
- [x] The Counter original layout and production SQL offline checks.
- [ ] Complete [The Counter validation](src/games/the_counter/README.md#validation-and-limitations) before enabling its rotation slot.
- [ ] Stress-test collective CPU, memory and PID ceilings and session isolation.
  Validate SSH routing in an authorized lab, including key-only management
  access, decoy separation, and refusal of shell commands and forwarding.

Offline regressions passed in the development workspace. Rust and live SSH
keypress passes for v0.7.2 were reported by the operator on 2026-12-18;
their detailed logs were not supplied. The operator also reported v0.7.3
Rust tests passing. The v0.9.1 branch compiled and passed 69 Rust tests, 34 offline Python tests,
three direct PTY keypress tests and local four-player Counter integration.
All 474 campaign steps completed in an automated transactional replay.
The production Docker/SSH checks remain pending. These results do not establish
production hardening or completion of the remaining release gates.

### Implementation queue

1. Resolve issues discovered during preview testing before merging to stable.
2. **The Counter** — implemented in v0.9.1 preview; local compile and integration
   passed, deployment SSH release gates remain pending.
3. **The Depths** — original shared dungeon, hunger, pets, corpses, loot and
   pseudonymous player listings.
4. **NetHack** — licensed upstream integration with an isolated terminal adapter.
5. **Packet Paddle**, **Brute Force Bricks**, **Packet Crossing** and
   **Port Invaders** — original terminal arcade games.
6. **Brogue CE** and **Angband** — licensed upstream integrations, subject
   to terminal-backend, licensing and sandbox verification.

Each new game is developed on its own `games/<id>` branch. New games remain
out of the stable rotation until tested and reviewed. See the
[implementation roadmap](docs/ROADMAP.md) for details. Rogue Access's optional
future improvements are tracked separately in its own README.

This prototype is not established as a hardened production honeypot.
