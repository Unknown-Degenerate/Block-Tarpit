# Local bot load testing

The CLI can launch user-selected numbers of locally controlled game sessions
for each of the six native, non-roguelike games: Block-Tarpit, The Counter,
Packet Paddle, Brute Force Bricks, Packet Crossing and Port Invaders. Rogue Access, The Depths and NetHack
are deliberately excluded. No SSH client can invoke this mode: the SSH
wrapper passes no arguments, and the benchmark rejects SSH_CONNECTION.

## Commands

```sh
cargo build --release --locked
target/release/fail2play --benchmark all --bots 8 --seconds 60
target/release/fail2play --benchmark block-tarpit --bots 16 --seconds 120
```

`all` runs the six games in sequence, never concurrently. Counts from
1 to 256 and durations from 1 to 3600 seconds are supported; the OS/container
may admit fewer threads. Use at least 5 seconds (prefer 60–120) to avoid
measuring only the matchmaking introduction. For local shell testing over an already-authorized administrative SSH login,
run the command with `env -u SSH_CONNECTION` (never expose the CLI to game
clients). The command returns an error
if any requested worker could not start, never reached input activity,
or reported a session error; the JSON report still records partial results.

For example, on the isolated Docker server after rebuilding:

```sh
./start.sh
docker compose exec -T fail2play /usr/local/bin/fail2play \
  --benchmark all --bots 16 --seconds 60 --report-dir /data/benchmarks
docker compose exec -T fail2play ls -l /data/benchmarks
```

The existing service-level CPU quota applies collectively to live sessions
and these bot threads. Use an idle test deployment rather than burdening
live users; high counts may hit the 64-PID container or memory limit. A
separate test deployment can use its own volume. Never remove the existing
score volume to run the test.

## What is exercised?

Each worker runs the actual game adapter, with paced legal inputs or
equivalent game actions and the real renderer writing into a counting sink.
It restarts a finished session until the common deadline. The bots are
load-generators, not guaranteed perfect puzzle solvers.

- Block-Tarpit: legal rotation, horizontal and hard-drop plans; matchmaking,
  attacks and local defensive bots use the ordinary session code.
- The Counter: legal movements and heuristic crate pushes in shared rooms
  of up to eight bots. Extra bots use another isolated test room.
- Packet Paddle: bot versus bot duels, up to 16 arenas per test database;
  a final unpaired bot plays the normal solo AI.
- Brute Force Bricks: steering, serving, charge and laser activation under
  the real physics and frame pacing.
- Packet Crossing: bounded time-expanded route planning and legal steps through
  the live traffic model, using the normal renderer and 100 ms frame pacing.
- Port Invaders: legal movement, lasers and defensive pulses with the
  actual projectile/formation simulation and terminal rendering.

All test databases are private temporary files, removed at the end of each
game. Score recording is disabled. Test users do not enter the production
matchmaking registry or alter any existing room, ranking or configuration.

## Interpreting the report

One unique JSON file per game/count is written into `benchmarks/` by
default or the explicit `--report-dir`. The path should be writable by the
local operator. In the Docker example the files persist in the data volume.

- `requested_bots`, `started_bots`, `active_bots`, `spawn_failed` and
  `worker_errors`: requested versus actually exercised sessions.
- `cpu_seconds`: Linux process CPU time (user and kernel, every thread),
  including bot planning, game logic, SQLite and rendering. No remote SSH
  encryption, network transport, PTY writer, score storage or sshd CPU is
  included.
- `wall_seconds`: full measured run, including worker shutdown.
- `cpu_percent_one_core`: 100 × CPU seconds / wall seconds, where 100%
  represents one fully utilized logical core. Can exceed 100% on a host.
- `cpu_percent_host`: the preceding figure divided by the host-online
  logical core count (the same basis used by start.sh).
- `cgroup_quota_cores` and `cpu_percent_quota`: visible cgroup v2 CPU quota
  and percentage consumed, if available.
- `cpu_seconds_per_started_bot`: collective CPU time divided by started
  worker count, not individual thread profiling.
- `sessions`, `actions`, `rendered_frames`, `rendered_bytes`: workload
  counters. Actions count attempted decisions, not guaranteed successful
  movements.

Raw host testing is not capped by Docker's 10% policy. Use the Docker
command to observe behavior under the service quota. A separate
whole-container measurement is needed to verify the complete SSH service's
aggregate CPU and memory use; this in-process test is not that measurement.
