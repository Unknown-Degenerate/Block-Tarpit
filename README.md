# The Counter

**Branch release: v0.9.1 preview · `games/the-counter`**

474 original puzzles, persistent shared board, up to eight players, automatic advancement and progressive ten-level difficulty bands.

[Detailed gameplay, controls, scoring and validation](src/games/the_counter/README.md).
Preserve the existing board database; real deployment stress and balance remain release gates.


The Counter is an original, persistent, **cooperative crate-pushing puzzle
campaign** for [Fail2Play](https://github.com/Unknown-Degenerate/Fail2Play/tree/main), the isolated SSH arcade
honeypot. Up to eight visitors share one room, push crates onto targets, and
advance together through **474 original levels**. Progress is stored in SQLite
and survives everyone disconnecting, and even container recreation.


## Contents

- [Quick start](#quick-start)
- [How to play](#how-to-play)
- [The campaign](#the-campaign)
- [Multiplayer and persistence](#multiplayer-and-persistence)
- [Scoring](#scoring)
- [Source layout](#source-layout)
- [Regenerating the level catalog](#regenerating-the-level-catalog)
- [Database upgrades](#database-upgrades)
- [Testing](#testing)
- [Release status](#release-status)

## Quick start

```sh
git checkout games/the-counter
cargo build --release

# Run locally. Open the same command in several terminals to play together;
# sessions that share a database path share the room.
TARPIT_COUNTER_DB="$PWD/counter.sqlite3" cargo run --release -- --game the-counter
```

The local database defaults to `counter.sqlite3` in the working directory. Over
SSH, the wrapper stores it at `/data/counter.sqlite3` in the persistent Docker
volume. Connect with a PTY (`ssh -t`); see
[Testing over SSH](#testing-over-ssh-isolated-lab-host) for a safe way to run
the container.

## How to play

Walk into a crate to push it one tile. Cover every target with a crate and the
whole room advances to the next level.

| Key | Action |
| --- | --- |
| `W` / `K` | Up |
| `A` / `H` | Left |
| `S` / `J` | Down |
| `D` / `L` | Right |
| `R` | Reset the current shared level (global cooldown applies) |
| `Q` / `Ctrl-C` | Disconnect |

Every action is a single keypress; **Enter is never required**. Input is
rate-limited to one action per 75 ms.

| Symbol | Meaning |
| --- | --- |
| `@` | You |
| `A`, `B`, … | Other players (session pseudonyms) |
| `$` | Crate |
| `o` | Target |
| `*` | Crate on a target |
| `#` | Wall |

Rules: you can push one crate at a time; you cannot pull crates, push chains of
crates, walk through walls, or enter another player's tile. Players are
identified by pseudonym only — source IPs and SSH usernames are never shown.
There is no automatic deadlock detection, so a crate pushed into a dead end
stays there until someone resets the level.

## The campaign

| Collection | Puzzles | Catalog IDs (stable, 1-based) |
| --- | ---: | --- |
| Introduction | 1 | 1 |
| Showcases | 3 | 2–4 |
| Legacy collection | 250 | 5–254 |
| Compact | 50 | 255–304 |
| Warehouse | 100 | 305–404 |
| Challenge | 70 | 405–474 |

Levels are at most 24 × 16 tiles, fully enclosed by walls, and support up to
eight players. The Compact, Warehouse and Challenge collections are independently
generated and are **not** conversions of any commercial Sokoban-style set. All
254 originally published levels and their solution certificates remain
byte-identical.

**Ordering.** A fresh campaign always starts with the introductory puzzle. The
rest are mixed in batches: levels 1–10 of every collection, then 11–20, then
21–30, and so on until each collection is exhausted. Each batch is shuffled, and
the three showcases are slotted into bands 1, 2 and 16 to roughly match their
difficulty. Every catalog ID appears exactly once, and the whole permutation is
saved in SQLite, so reconnecting or resetting never reshuffles it. The HUD shows
the campaign *step*, not the catalog ID.

**Completion.** The final level freezes its solved board, announces that the
campaign is complete, and closes the participating sessions normally. After
those sessions leave (or their leases expire) the next visitor starts a fresh,
newly shuffled campaign.

**Solvability.** Every level has a concrete legal solution in
`levels.solutions`, replayed independently by both Python and Rust. The Python
check also rejects duplicate layouts under rotation and reflection (ignoring the
player start). Generation budget and crate count are only proxies for difficulty;
there has been no human playtesting or optimal-length analysis.

## Multiplayer and persistence

- **Capacity:** up to 8 players. Each gets a stable player ID that is preserved
  across level changes.
- **Validation:** every move is validated against the latest shared board inside
  a SQLite immediate transaction. Clients never send board state.
- **Advancing:** a winning push loads the next level and moves everyone to safe
  spawn positions in one atomic step. Stale moves or resets from the previous
  level are ignored.
- **Leases:** a clean quit removes you immediately; an unresponsive player
  expires after 30 seconds.
- **Reset:** restores only the current level and respawns active players. There
  is a global 45-second cooldown, and the last 16 resets are kept in the
  database.
- **Refresh:** clients poll roughly every 500 ms, and progress is checkpointed
  every 30 seconds.
- **Durability:** the current level, crate positions, revision history, reset log
  and player-ID sequence persist across disconnects and container recreation.

## Scoring

Score is the sum, over every level a session plays, of the highest target
coverage that session itself achieved through its own successful pushes.

- A winning push is credited with the previous level's full target count, not
  the next room's starting coverage.
- An automatic advance banks each session's best contribution for the old level
  once; walking and resets add nothing.
- Other players keep their own earned scores when a peer finishes a level.
- The per-game high-score record also stores the campaign step reached (up to
  474), so saved depth can exceed 255 without wrapping.

Inspect the independent Counter scoreboard as the operator:

```sh
./highscores.sh the-counter
```

Score never grants access and does not measure anyone's total contribution.

## Source layout

All paths are under `src/games/the_counter/` unless noted.

| File | Purpose |
| --- | --- |
| `mod.rs` | Game adapter: key handling, rendering, polling loop, launch |
| `model.rs` | Room and level model, movement rules, size/player/cooldown limits |
| `store.rs` | SQLite persistence, transactions, migrations, campaign ordering |
| `schema.sql` | Current (v3) schema; `schema_v1.sql` and `schema_v2.sql` are kept for migration tests |
| `migration_*.sql` | Fixtures used to test v1 → v2 → v3 upgrades |
| `levels.txt` | The 474 level layouts |
| `levels.solutions` | One legal solution certificate per level |
| `generate_levels.py` | Generates the original 254 levels |
| `expand_levels.py` | Deterministically appends the 220 newer levels |

Shared code touched by this branch: `src/rotation.rs` (three-title schedule
tests), `src/score.rs` (depth widened to `u16`), `src/terminal.rs` (shared
single-keypress I/O) and `highscores.sh` / CI (`the-counter` as a selectable game).

## Regenerating the level catalog

No external assets are needed:

```sh
python3 src/games/the_counter/generate_levels.py   # original 254 levels
python3 src/games/the_counter/expand_levels.py     # 220 additional levels
python3 tests/test_counter_schema.py               # verify catalog and migrations
```

## Database upgrades

v0.9.1 upgrades the Counter database to **schema v3** in a single immediate
transaction. A v0.9.0 database keeps its layout ID, crate positions, revision
history, reset log and player-ID sequence, and keeps its existing campaign
prefix; the not-yet-played levels, old and new, are shuffled by batch after it.
This can briefly send a migrated campaign back to easier puzzles. v1 rooms
migrate through the v2 schema. Active memberships are cleared during an upgrade,
and a previously solved board advances when the next player joins.

Before upgrading: stop old Counter sessions and back up the volume. Never delete
the database or run `docker compose down -v`. Downgrading after the upgrade
requires restoring the old database from backup. Other titles' score tables are
unchanged.

## Testing

```sh
cargo test
cargo build --release
python3 tests/test_counter_schema.py        # catalog, certificates, migrations
python3 tests/test_live_keypress.py         # single-keypress PTY contract
python3 tests/test_counter_multiplayer.py   # four-player integration test
```

The multiplayer test uses a disposable database. It covers four participants,
crate persistence, reset, level advancement and reconnect, then a separate
final-level fixture to confirm campaign completion and restart.

### Testing over SSH (isolated lab host)

Use a disposable score volume on a dedicated host, never a production service.
CI selects each title independently in the same way.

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

## Release status

Completed (as reported in the branch's earlier validation run):

- [x] All 474 layouts and solution certificates replayed in independent Python
  and Rust checks; rotation/reflection duplicates rejected.
- [x] All 474 levels completed in one automated Rust campaign through the
  transactional store, with no repeated layout IDs.
- [x] Catalog hashes, v1/v2 migration, persistence, capacity, ordering, reset,
  stale-action and concurrent-push tests.
- [x] Release binary built; single-key and Ctrl-C PTY tests passed; four local
  sessions verified shared moves, persistence, reset cooldown, advancement and
  reconnect; final completion recorded depth 474 and restarted the campaign.

Still open before merging to `main`:

- [ ] Repeat the compiled tests against the isolated Docker SSH service.
- [ ] Review real difficulty, multiplayer congestion, resource limits, abrupt
  disconnects and score persistence under deployment constraints.
- [ ] Confirm CPU, memory and process caps hold across all eight sessions.
- [ ] Merge only after validation; leave `rotation.conf` unchanged until then.

The level pack has solution certificates, not a difficulty rating or human
playtesting.
