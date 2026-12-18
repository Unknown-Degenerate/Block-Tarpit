# Block-Tarpit

An original falling-block terminal game in Fail2Play. Play on a 10 × 16
well with the seven tetrominoes, next-piece preview, piece statistics, score,
and line counter. The fictional challenge is **2000 lines for release**.
Completion closes the decoy session; it never grants a host shell.

## Controls

| Key | Action |
| --- | --- |
| A / D | Move left / right |
| W | Rotate |
| S | Soft drop |
| X | Hard drop |
| Q / Ctrl-C | End the session |

Every action uses a single keypress, without Enter. Gravity advances
independently every 850 ms. Interactive terminals render colored blocks;
non-PTY streams use plain ASCII. See the
[shared keypress implementation](../../../README.md#mandatory-immediate-keypress-input).

## Play

From the Fail2Play repository root:

```sh
cargo run --release -- --game block-tarpit
```

Connect to the isolated SSH service when Block-Tarpit is the daily game:

```sh
./start.sh
ssh -tt -p 2222 visitor@127.0.0.1
```

Open a second independent SSH terminal to test a duel. An operator can
test the standalone game directly in a running container regardless of the
daily schedule:

```sh
docker compose exec -u visitor fail2play /usr/local/bin/fail2play --game block-tarpit
```

## Multiplayer: ADH-D-DoS

**ADH-D-DoS** means "a denial of service aimed at the other well." It is
an in-game garbage mechanic, not a network denial-of-service attack.

When two unpaired players connect, both games pause for two seconds and
display **A new challenger has arrived** with alternating highlighted
frames. The second well then displays the rival's board. A disconnected
or defeated rival returns the remaining player to solo play. Additional
unpaired players can form independent matches.

| Lines cleared with one piece | Attack |
| ---: | --- |
| 0–1 | None |
| 2 | One garbage row |
| 3 | Two garbage rows |
| 4 (1st, 2nd, 3rd quad of cycle) | Three ordinary garbage rows |
| 4 (4th quad of cycle) | One special formation, instead of ordinary garbage |

The cycle counts **four-line clears**, not individual lines. Each player's
cycle starts at zero for a new duel. Solo play does not count; single,
double and triple clears do not advance or reset it. After every fourth
quad the cycle starts again. A new opponent or match connection failure
resets the partial cycle.

Ordinary garbage rows have a single randomly positioned hole. Garbage rises
from the bottom and can cause a top-out. The receiving game chooses a
special formation based on its actual settled board after pending
ordinary rows have been added.

| Occupied settled rows on the receiver | Eligible formations |
| ---: | --- |
| 0 | 1–9 |
| 1–2 | 1–10 |
| 3 or more | 1–9 |

The active piece is excluded from the occupied-row count. The last received
special formation is excluded even if otherwise eligible; no identical
special layout can be received twice in succession in one game, including
when multiple special attacks arrive together or ordinary rows arrive in
between. Formation 10 is one possible random selection, not a guaranteed
attack. Eligibility is checked again before each incoming special attack.

## Quad-clear garbage formations

Ten columns; `#` is a garbage block, `.` is empty. Rows are shown in
final top-to-bottom order. These are the supplied ten-bit masks; the game
preserves their gaps exactly, including unsupported cells.

### 1. Formation 1

```text
#.#.#.#.#.
.#.#.#.#.#
```

### 2. Formation 2

```text
..#....#..
.#.####.#.
#...##...#
```

### 3. Formation 3

```text
....##....
..##..##..
##..##..##
```

### 4. Formation 4

```text
..######..
.##.##.##.
.########.
..#.##.#..
```

### 5. Formation 5

```text
###....###
#.#.##.#.#
###....###
```

### 6. Formation 6

```text
#........#
.########.
.########.
#.#.##.#.#
```

### 7. Formation 7

```text
..#....#..
.###..###.
##.####.##
```

### 8. Formation 8

```text
#........#
##..##..##
#.######.#
```

### 9. Formation 9

```text
.########.
.########.
#.#.#.#.#.
```

### 10. Formation 10

```text
#.........
#.........
#.........
#.........
#.........
#.........
#.........
.#.#.#.#.#
```

Formation 10 adds eight rows and is eligible only when the receiver has
exactly one or two occupied settled rows at delivery time. The most recently
received special formation is always excluded from the next special selection.

The diagrams match the supplied masks in [garbage.rs](garbage.rs).

## Scoring

| Event | Solo | Duel |
| --- | ---: | ---: |
| Piece placed | 5 | 10 |
| Line cleared | 100 | 200 |

Only events occurring during an active duel receive double points. Actual
line counts toward the challenge are not doubled. High scores are persisted
per game; operators can view them using `./highscores.sh block-tarpit`
from the repository root. See the [project README](../../../README.md#high-scores)
for retention, privacy and migration details.

### Upgrade from v0.7.2

Rebuild/recreate the container using `./start.sh`. The ephemeral match
registry under /run now stores 160-cell snapshots rather than 144-cell
snapshots. Existing sessions end during recreation. Keep the high-score
volume: do not use `docker compose down -v`. If using a custom local
match database, use a fresh database path with the new build. Historic
scores remain available, but the wider well changes gameplay difficulty.

## Validation status — v0.7.3 preview

- [x] Offline mask geometry, documentation, shapes and 160-cell matchmaking
  SQL checks.
- [x] v0.7.2 Rust compilation, unit tests and live SSH keypresses passed
  (operator report, 2026-12-18).
- [ ] Rebuild v0.7.3 and run Rust tests for the new well, per-duel cadence,
  nonrepeating formations, eligibility and snapshot geometry.
- [ ] Repeat the live SSH keypress tests with the wider well.
- [ ] Run the compiled direct-terminal PTY regression; its result was not
  separately reported.
- [ ] Test live matchmaking with two, three and four SSH sessions.
- [ ] Exercise double, triple and quad clears against a rival, including
  fourth-quad cadence, no-repeat rule, formation 10 eligibility, score
  multipliers, top-out and return to solo.
- [ ] Test abrupt disconnects, stale match cleanup and score persistence
  during live multiplayer.
- [ ] Verify the shared resource limits under concurrent play.

Repeat the available checks from the repository root:

```sh
cargo test
python3 tests/test_garbage_formations.py
python3 tests/test_match_db.py
cargo build --release
python3 tests/test_live_keypress.py
# Only when the isolated SSH service is running Block-Tarpit:
python3 tests/test_live_keypress.py --ssh block-tarpit
python3 tests/test_duel_ssh.py
```

The earlier v0.7.2 passes are operator-reported; v0.7.3 Rust and live
multiplayer/SSH validation remains pending.
