# Brute Force Bricks — v0.13.1 preview

Original Rust terminal brick-breaking game. Inspired by the supplied arcade
prototype's mechanics; no external code, commercial layouts or artwork.

## Play

```sh
cargo build --release --locked
target/release/fail2play --game brute-force-bricks
```

The compact 60 × 18 arena fits an 80 × 24 SSH terminal, with 12 five-cell
brick columns and six rows. The physics runs at approximately 30 Hz using
four collision substeps, aspect-aware angled rebounds, and increasing ball
speed. Six original layouts cycle indefinitely with mirrored layouts and
increasing armor (up to three HP). Speed increases through stage 13; the
30-minute session limit bounds endless play. Steel never needs to be cleared.

| Key | Action |
| --- | --- |
| A/H/4/←, D/L/6/→ | Move left/right; brief continuation on a tap |
| Space / ↑ | Serve |
| G | Toggle continuous glide |
| S / ↓ | Stop movement |
| P | Pause/resume |
| Q / Ctrl-C | Quit |

The paddle is 10 cells wide (16 while widened). Three initial lives, five
maximum. Missing the last active ball consumes a life. Serve after a miss
or stage advance. Compatible terminals display colored bricks and balls;
TERM=dumb and noninteractive output use ASCII.

| Item | Effect |
| --- | --- |
| # / 2 / 3 | One-, two-, or three-hit bricks |
| X | Indestructible steel |
| W | Wider paddle for about 15 active seconds |
| S | Slower balls for about 10 active seconds |
| M | Split a ball into three (at most six active balls) |
| + | Extra life, maximum five |

Destroyed bricks have a 14% seeded chance of spawning one of four power-ups.
Catch falling items; at most 12 can exist. Paddle rebounds reset the
consecutive-hit combo; the bonus grows by two points per hit up to 20.
A life loss or stage change clears temporary effects.

## Scoring and session safety

10 points per damage hit plus the combo bonus, 40 per destroyed brick,
100 per caught power-up, and 250 × stage for clearing a stage. The existing
per-game score database and prior records are retained. Because physics and
scoring changed, old and new scores are not directly comparable. Solo only;
no persistent in-progress saves. Idle recognized input for 300 seconds
or a 30-minute total session closes the connection; quitting/disconnecting
normally is always possible. No actual access is granted, and no bans or
authentication changes are made. Existing shared CPU and container limits
remain unchanged.

## Validation

```sh
cargo test --locked
cargo build --release --locked
python3 tests/test_brute_force_bricks_pty.py --complete
python3 tests/test_live_keypress.py
python3 tests/test_game_scores.py
```

For real SSH, pin `brute-force-bricks` in rotation.conf on an isolated test
deployment, run `./start.sh`, then run the PTY test with
`--ssh --complete`. Inspect scores with `./highscores.sh brute-force-bricks`.

- [x] Bounded physics, armor/steel, combo, multiball/life cap, glide/stop,
  pause, distinct layouts, stage advancement and legal first-stage clear
  in Rust tests.
- [x] 109 Rust tests, release build, local PTY controls, actual damage,
  complete three-life defeat, terminal restoration, disconnect and score
  persistence; legacy records preserved.
- [ ] Complete six-stage legal-input playthrough under the new physics.
- [ ] Human balance and terminal variation.
- [ ] Docker SSH and collective CPU/memory/PID measurement.
- [ ] Stable integration.

Fixed compact arena instead of the prototype's 60 × 24 field to fit standard
terminals. Timing may slow under CPU contention. Endless later stages reuse
the six original patterns; difficulty is deliberately capped.
