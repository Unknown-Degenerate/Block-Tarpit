# Block-Tarpit — v0.13.6 preview

An original falling-block terminal game in Fail2Play. Play on a 10 × 20
well (16 visible rows plus four hidden rows) with the seven tetrominoes, next-piece preview, piece statistics, score,
and row counter. The displayed milestone is **2000 rows for release**.
The row counter continues past 2000 without automatic completion or a
time limit. Play ends on game over, voluntary exit, disconnect or failed
output; gameplay never grants a host shell.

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
| W | Rotate clockwise |
| Z | Rotate counterclockwise |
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

The v0.13.6 preview temporarily pins `rotation.conf` to Block-Tarpit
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
| Exactly 4 (first three in cycle) | Three ordinary garbage rows |
| Exactly 4 (fourth in cycle) | One original special formation |
| 5–20 | One special formation with exactly as many rows as cleared |

Only exactly four total cleared rows advance the quad cycle. Larger
cascades always send an exact-height special and neither advance nor reset
that counter. Solo clears do not count; new matches reset the cycle.

### Quad-triggered cascade

A direct clear of at least four rows enables fragment gravity for that
lock. Surviving connected fragments of each piece fall as rigid groups;
unrelated blocks never fuse. Garbage row segments remain connected
across their solid cells. Hidden rows participate. Additional completed
rows clear and settle until stable. Smaller clears retain ordinary
row-shift gravity. Every cleared row scores and counts toward release;
the entire chain generates one attack based on total rows.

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
special formation motif is excluded even if otherwise eligible; no identical
special layout can be received twice in succession in one game, including
when multiple special attacks arrive together or ordinary rows arrive in
between. Formation 10 is one possible random selection, not a guaranteed
attack. Eligibility is checked again before each incoming special attack.
Cascade attacks repeat or truncate the selected motif to exactly the
cleared height. Formation 10 additionally requires at least eight cascade
rows. A bounded transaction queues exact cascade heights independently of
ordinary and four-quad attacks. Existing match registries migrate in place;
restart all game instances together. High-score storage is unchanged.

## Bots and superhuman-play protection

Block-Tarpit can summon progressively stronger defensive opponents when
superhuman play is detected. The defensive challenge consists of up to
five bot waves and a final master opponent. Each opponent plays a separate
well under the ordinary movement, scoring and garbage rules. Existing
human duels take precedence and are never interrupted by defensive bots.

The session displays defensive warnings and returns to ordinary gameplay
after the challenge. Players can quit at any time. This protection is a
game mechanic, not proof of cheating, a ban or an authentication decision.

Operators can also watch independent bot-versus-bot exhibitions; see the
command below.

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

## Validation status — v0.13.6 preview

The preceding v0.13.5 preview passed 130 Rust tests, release build,
seven local native-game PTY checks, private master-pilot PTY test and
garbage formation regressions passed for this branch.

- [x] Automated checks for defensive waves, master opponent, warning display,
  real-duel precedence and legal opponent movement.
- [x] Rust tests: 200-cell hidden-buffer behavior, scoring, special
  formations, actual local garbage exchange, two/four-player registry.
- [x] Local defensive session and clean exit verified.
- [ ] Complete real SSH defensive escalation and master play; evaluate
  balance and fairness for human players.
- [ ] Real SSH matchmaking with two, three and four players, top-outs,
  garbage cadence, disconnects and score persistence.
- [ ] Measured shared CPU/memory/PID limits with concurrent SSH sessions.
- [ ] Stable integration and validated UTC rotation.

```sh
cargo test --locked
cargo build --release --locked
python3 tests/test_garbage_formations.py
python3 tests/test_match_db.py
python3 tests/test_live_keypress.py
# Only when the isolated SSH service is running this game:
python3 tests/test_live_keypress.py --ssh block-tarpit
python3 tests/test_duel_ssh.py
```

## Watch local bot battles

```sh
cargo build --release --locked
FAIL2PLAY_BOT_DUEL="hunter seer" BOT_KEY_MS=45 target/release/fail2play --game block-tarpit
```

The two styles may be `steady`, `hunter` or `seer`. Set `BOT_SEED=42`
for a repeatable match. `BOT_KEY_MS` controls the delay between bot actions.
Ctrl-C stops the spectator session; run `tput cnorm` if the cursor remains
hidden. This is an operator-side exhibition, separate from live SSH matches
and the headless CPU benchmark.


### Test the live detector with the master pilot (local only)

```sh
FAIL2PLAY_MASTER_TEST=1 target/release/fail2play --game block-tarpit
python3 tests/test_block_tarpit_master_pty.py
```

The master pilot uses ordinary key actions and the real detector; it
does not force any warning, join matchmaking or save scores. Ctrl-C quits.


### Survival-focused pilot and all-bot evaluation

```sh
BOT_SEED=17 FAIL2PLAY_SURVIVOR_TEST=1 target/release/fail2play --game block-tarpit
```

This separate endurance pilot favors safe placements and preview lookahead
while the original master and Divine Smite remain aggressive. Run the
[operator bot lab](../../../docs/BLOCK-TARPIT-BOT-LAB.md) to compare all
11 configurations in round-robin duels and solo survival. Send its CSV
for analysis. Private pilots never write player scores or join matchmaking.
Endurance rankings have not been measured yet.

The local Survivor pilot slows down during solo play and accelerates during defensive duels. See [the bot lab](../../../docs/BLOCK-TARPIT-BOT-LAB.md).
