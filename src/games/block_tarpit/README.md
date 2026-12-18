# Block-Tarpit

An original falling-block terminal game in Fail2Play. Play on a 9 × 16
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
| 4 | One of the ten quad-clear formations below |

Ordinary garbage rows have a single randomly positioned hole. Quad clears
use the formations instead of ordinary rows. Garbage rises from the bottom
and can cause a top-out. The receiving game chooses a formation based on
its actual settled board, after applying any pending ordinary rows.

| Occupied settled rows on the receiver | Eligible formations |
| ---: | --- |
| 0 | 1–9 |
| 1–2 | 1–10 |
| 3 or more | 1–9 |

The falling piece is excluded from this count. Eligibility is recalculated
before each incoming formation. Formation 10 is a possible random selection,
not a guaranteed attack when the receiving well has one or two occupied rows.

## Quad-clear garbage formations

Nine columns; # is a garbage block, . is empty. Rows are shown in their final top-to-bottom order. These original designs use open gaps and low block density to provide a more readable puzzle rather than nearly solid garbage walls. All columns are supported by the bottom row.

### 1. Scattered islands

```text
.#...#...
.##.##.#.
```

### 2. Broken stair

```text
#........
##....#..
###..##..
```

### 3. Offset mesas

```text
......#..
...##.#..
..###.##.
```

### 4. Forked escarpment

```text
..#......
.##......
.###...#.
####.#.##
```

### 5. Double steps

```text
.#.......
.##......
.###.#...
.###.##.#
```

### 6. Central spire

```text
....#....
...##....
..###..#.
#.####.#.
```

### 7. Hill and island

```text
.#.......
###....#.
####..##.
```

### 8. Offset pocket

```text
.....#...
.##..##..
.##.###.#
```

### 9. Zigzag shore

```text
...#.#..#
#.##.##.#
```

### 10. Stepped tower

```text
.......#.
.......#.
.......##
......###
......###
...#..###
#.###.###
```

Formation 10 is eligible only when the receiver has exactly one or two nonempty settled rows at delivery time.


The diagrams are the exact original masks in [garbage.rs](garbage.rs).
They are not copies of commercial game layouts.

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

## Validation status — v0.7.2 preview

- [x] Original geometry, formation eligibility, shapes, and matchmaking SQL
  checks passed offline.
- [x] Rust compilation and unit tests passed (operator report, 2026-12-18).
- [x] Immediate keypresses through live SSH passed (operator report, 2026-12-18).
- [ ] Run the compiled direct-terminal PTY regression; its result was not
  separately reported.
- [ ] Test live matchmaking with two, three and four SSH sessions.
- [ ] Exercise double, triple and quad clears against a rival, including
  formation 10 eligibility, score multipliers, top-out and return to solo.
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

The operator reports successful compilation, unit tests and live SSH
keypress tests; the exact logs and multiplayer integration results have
not yet been recorded in this workspace.
