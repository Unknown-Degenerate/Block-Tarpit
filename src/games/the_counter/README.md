# The Counter — v0.9.0 preview

An original persistent cooperative crate-pushing campaign. All connected
players share the current level, push crates onto targets, and automatically
advance when every target is covered. Progress survives when everyone leaves.
There are **254 original puzzles**, with no imported commercial levels or
artwork.

## The level pack

- Level 1: the original 13 × 9 introductory room.
- Levels 2–4: three independently generated showcase puzzles (compact,
  corridor-rich and larger warehouse).
- Levels 5–254: 250 original generated puzzles in ten broad generation
  difficulty bands, varying dimensions, obstacle placement, target positions
  and crate counts.
- Variable rectangular maps up to 24 × 16; actual pack sizes are smaller
  than those implementation ceilings. All maps have sealed boundaries.
- Every level has a concrete legal solution in `levels.solutions`. The
  deterministic authoring generator `generate_levels.py` constructs puzzles
  by moving crates backwards from a solved state; reversing those movements
  produces a forward solution. Offline and Rust tests replay the witnesses.
  They are not necessarily shortest solutions or optimal difficulty ratings.

No puzzles were transcribed from the supplied screenshots or commercial
warehouse game. The three showcase puzzles and additional 250 layouts
were created independently. All ASCII layouts are in `levels.txt`;
neither external graphics nor external downloads are required.

## Controls

| Key | Action |
| --- | --- |
| W / K | Up |
| A / H | Left |
| S / J | Down |
| D / L | Right |
| R | Reset the current shared level |
| Q / Ctrl-C | Disconnect |

Every action uses one keypress without Enter. Walk into a crate to push it
one tile. You cannot pull crates, push crate chains, cross walls or occupy
another participant's tile. `@` marks you, letters mark peers, `$` is a crate,
`o` is a target, and `*` is a crate on a target. Session pseudonyms identify
players without exposing source addresses or SSH usernames.

## Persistent multiplayer and progression

The room admits up to eight players. All movements are validated against the
latest shared board inside a SQLite immediate transaction. A winning push
loads the next level and moves all active players to safe spawn positions
atomically, preserving their IDs. The winning player and peers receive the
new board; stale moves/reset requests from the previous level are ignored.
The current level and crates survive disconnects and container recreation.

The final level freezes the solved board, announces campaign completion
and closes participating sessions normally. After those sessions leave or
their leases expire, the next connection starts a fresh campaign. No game
completion grants a host shell.

Reset restores only the current level and respawns active players. It has a
global 45-second cooldown, and the previous 16 resets remain in the database.
Normal quits clean up membership; unresponsive players expire after a
30-second lease. Clients receive updated frames approximately every 500 ms.
Additional players can move out of one another's way. A badly blocked puzzle
can still be reset; there is no runtime solver or automatic deadlock rescue.

## Database upgrade

The SSH wrapper uses `/data/counter.sqlite3` in the existing persistent
Docker volume. v0.9.0 migrates the v1 schema in one transaction: level one
retains its original board geometry and crate positions, reset history and
player ID sequence. Previously active memberships are cleared on upgrade,
because old processes cannot continue against the new schema. A previously
solved level-one room resumes at level two on the next connection.

Stop old Counter sessions before upgrading. Back up the existing volume before
a production upgrade; do not delete the database or use `docker compose down -v`.
The other titles' score tables and matching databases are unchanged.
Downgrading after the schema upgrade requires restoring the old Counter
database from a backup.

## Scoring

Score sums the greatest target coverage earned by each session through its
own successful pushes in each level it plays. A winning push receives the
previous level's full target count, not the next room's initial coverage.
An automatic advance banks the previous level's best contribution once;
resets and walking give no additional points. Other participants retain
their own earned scores when a peer finishes a level. The per-game high-score
record also stores the highest level reached. Score never grants access
or represents everyone's contribution.

Operators can inspect the independent scoreboard:

```sh
./highscores.sh the-counter
```

## Local validation

```sh
cargo test
cargo build --release
python3 tests/test_counter_schema.py
python3 tests/test_live_keypress.py
python3 tests/test_counter_multiplayer.py
TARPIT_COUNTER_DB="$PWD/counter.sqlite3" cargo run --release -- --game the-counter
```

Multiple terminals with the same database path cooperate. The local default
is `counter.sqlite3` in the working directory. The integration test uses a
disposable database: it tests four participants, crate persistence, reset,
level advancement and reconnect, then a separate final-level fixture to
verify campaign completion and restart.

## SSH validation (isolated test host)

This adapter is compiled into the allowlist but **not added to the default
rotation**. Test with a fresh disposable score volume on a dedicated lab host,
not a production service. CI temporarily selects each title independently.

```sh
cp rotation.conf rotation.conf.counter-backup
printf '%s\n' the-counter > rotation.conf
export FAIL2PLAY_SCORE_VOLUME=fail2play_counter_test
./start.sh
python3 tests/test_live_keypress.py --ssh the-counter
python3 tests/test_counter_multiplayer.py --ssh
./highscores.sh the-counter
docker compose down
mv rotation.conf.counter-backup rotation.conf
unset FAIL2PLAY_SCORE_VOLUME
```

## Validation and limitations

- [x] All 254 distinct original layouts and solution certificates replayed
  independently in Python, including boundary and player-capacity checks.
- [x] Offline production SQLite checks for schema, persistence, rollback,
  unique positions, bounded reset history and v1 database migration.
- [ ] Compile Rust and execute the Rust solution, transaction, progression,
  score and migration tests.
- [ ] Execute local compiled PTY and multi-session integration tests, then
  repeat with a fresh isolated SSH service.
- [ ] Review actual difficulty, multiplayer congestion, resource limits,
  abrupt disconnects and score persistence under the deployment constraints.
- [ ] Merge only after validation; leave default rotation unchanged until then.

The authoring environment has no Cargo/Docker toolchain; Rust and live tests
have not been executed here. Original puzzle generation provides solution
certificates, not an optimal difficulty rating or human playtesting.
