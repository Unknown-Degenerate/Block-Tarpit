# Block-Tarpit — v0.13.2 preview

An original falling-block terminal game in Fail2Play. Play on a 10 × 20
well (16 visible rows plus four hidden rows) with the seven tetrominoes, next-piece preview, piece statistics, score,
and line counter. The fictional challenge is **2000 lines for release**.
Completion closes the decoy session; it never grants a host shell.

## Playfield and vanish zone

The four topmost rows are a hidden buffer. The engine retains all 200
cells, but displays only the bottom 160 in both local and rival wells.

```text
            10 columns
         +----------+
Hidden   |..........|  row 0
(4 rows) |..........|  row 1
         |..........|  row 2
         |..........|  row 3
         +----------+  visible ceiling
Visible  |          |  row 4
(16 rows)|   ...    |
         |          |  row 19
         +----------+
```

Internal indices run from zero at the top to 19 at the bottom. New pieces
appear with their lowest cells on row 4. Their upper cells may remain hidden
until gravity brings them into view. Hidden cells participate in collision,
row clearing, upward garbage shifts and the settled-row count used for
formation 10. A partial lock in the buffer retains the blocks; clearing
lower rows can bring them back into view. A blocked spawn, a lock entirely
inside the buffer, or garbage overflow past row 0 ends the game. The hidden
rows are not discarded or shown in the opponent's terminal view.

For background on the general concept, see
[TetrisWiki — Playfield](https://tetris.wiki/Playfield#Vanish_zone).

The first and every subsequent frame begins with `ACCESS VERIFICATION`
in solo play, during the challenger introduction, and during duels.
The opening screen and recurring header do not display the project or game name.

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
[shared terminal implementation](../../terminal.rs).

## Play

From the Fail2Play repository root:

```sh
cargo run --release -- --game block-tarpit
```

The v0.13.2 preview temporarily pins `rotation.conf` to Block-Tarpit
for testing. Rebuild/recreate the isolated SSH service and verify the active
title before connecting:

```sh
./start.sh
docker compose exec -T fail2play /usr/local/bin/fail2play --today
ssh -tt -p 2222 visitor@127.0.0.1
```

Open a second independent SSH terminal to test a duel. To return to daily
rotation, uncomment the validated game IDs in `rotation.conf` and rebuild using
`./start.sh`. An operator can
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

## Defensive opponents

The detector is a gameplay heuristic, not proof that a human is a bot.
It samples actual placed pieces and cleared lines every 250 ms in a
15-second rolling window. After at least 12 seconds, an average of at least
180 placements and 48 lines per minute, including at least 12 placements
and three lines in the latest five seconds, qualifies as exceptional play.
Ordinary play, input spam without results, and stale samples cannot trigger
another wave. No flags are saved to the score database or used for real
authentication or bans.

During solo play the first qualifying event triggers a 2.4-second
introduction. Two lines in the center flash every 300 ms: top, bottom,
both, neither; the sequence repeats twice.

```text
bot play detected
enacting defensive measures
```

The local bot has its own well, uses the same legal rotation, movement,
drop, hidden buffer, garbage and double-score rules as human rivals. Waves
1–5 value quad clears and open edge wells, and progressively play faster.
The master optimizes survival and attack pressure with a bounded two-piece
lookahead; it has no quad-specific preference.

| Wave | Placement interval |
| --- | ---: |
| 1 | 1,900 ms |
| 2 | 1,300 ms |
| 3 | 900 ms |
| 4 | 600 ms |
| 5 | 380 ms |
| Master | 180 ms |

Survive until the bot tops out or until 90 seconds of active duel time
elapse. After a wave, the next one requires 30 accumulated seconds of solo
play and fresh exceptional results. A real duel delays or pauses this
cooldown; ordinary play suppresses further waves. No bot can interrupt a
human duel: matchmaking withdrawal checks the actual database pairing
atomically. The player returns to matchmaking after a bot wave, and
no synthetic player or high score is registered.

After surviving five waves and meeting the same cooldown and detection
conditions, the master appears once per connection with this flashing
warning:

```text
Defensive measures insufficient
Enacting Divine Smite
```

The player can quit immediately, including during a warning. The master
is beatable in principle; survival does not summon unlimited masters.
Detection thresholds and difficulty need real human versus automated-play
balance testing. The planner is bounded and cannot see any additional
future pieces beyond the visible preview, but can evaluate legal placements
more rapidly than a human.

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
from the repository root. See the [project README](../../../README.md)
for retention, privacy and migration details.

### Upgrade from v0.7.3

Rebuild/recreate the container using `./start.sh`. The ephemeral match
registry under /run now stores 200-cell snapshots rather than 160-cell
snapshots. Existing sessions end during recreation. Keep the high-score
volume: do not use `docker compose down -v`. If using a custom local
match database, use a fresh database path with the new build. Historic
scores remain available, but the hidden buffer changes gameplay difficulty.

## Validation status — v0.13.2 preview

- [x] Rust tests: header and centered warning phases; timing and cooldown;
  five waves then master; recent performance detection; atomic human-duel
  precedence; all six tiers play legal moves and clear lines; ordinary tiers
  produce quads on the seeded test.
- [x] Rust tests: 200-cell hidden-buffer behavior, scoring, special
  formations, actual local garbage exchange, two/four-player registry.
- [x] Actual session loop with paced legal input triggered the warning
  and accepted quit (12.48 seconds, local test; no SSH transport).
- [ ] Complete real SSH defensive escalation including actual detection
  against fast player input, surviving all five waves, quiet recovery and
  master play. Unit tests use controlled virtual time.
- [ ] Real SSH matchmaking with two, three and four players, top-outs,
  garbage cadence, disconnects and score persistence.
- [ ] False-positive/false-negative measurements with human and automated
  play; tune detection and bot difficulty.
- [ ] Measured shared CPU/memory/PID limits with concurrent sessions.
- [ ] Stable integration and validated seven-game UTC rotation.

```sh
cargo test --locked
env -u TARPIT_MATCH_DB cargo test --locked live_fast_input_triggers_warning_and_accepts_quit -- --ignored
cargo build --release --locked
python3 tests/test_garbage_formations.py
python3 tests/test_match_db.py
python3 tests/test_live_keypress.py
# Only when the isolated SSH service is running this game:
python3 tests/test_live_keypress.py --ssh block-tarpit
python3 tests/test_duel_ssh.py
```

## Operator CPU load test

```sh
target/release/fail2play --benchmark block-tarpit --bots 8 --seconds 60
```

See [local bot benchmarking](../../../docs/BOT-BENCHMARK.md) for private test rooms,
per-game CPU reports and Docker resource limits.

### Watch local bot battles

```sh
cargo build --release --locked
FAIL2PLAY_BOT_DUEL="hunter seer" BOT_KEY_MS=45 target/release/fail2play --game block-tarpit
```

The two styles may be `steady`, `hunter` or `seer`. Set `BOT_SEED=42`
for a repeatable match. `BOT_KEY_MS` controls the delay between bot actions.
Ctrl-C stops the spectator session; run `tput cnorm` if the cursor remains
hidden. This is an operator-side exhibition, separate from live SSH matches
and the headless CPU benchmark.
