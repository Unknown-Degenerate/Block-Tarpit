# Brute Force Bricks — v0.13.0 preview

An independent, original Rust terminal brick-breaking campaign. All layouts,
physics, ASCII glyphs and scoring rules are written for Fail2Play; no
third-party game source, commercial levels or assets are included.

## Mechanics and stages

The 41-column by 16-row arena has eight brick slots per band, across four
bands. Original patterns and growing brick hit-point totals make each stage
harder. The simulation advances at a fixed per-stage interval, without
catch-up bursts or external timers. Axis-separated cell collisions and
horizontal rates of one, two or three thirds of a cell per tick prevent
thin bricks from being skipped.

| Stage | Name | Base frame interval |
| --- | --- | --- |
| 1 | Handshake | 110 ms |
| 2 | Checksum | 100 ms |
| 3 | Relay | 90 ms |
| 4 | Circuit | 80 ms |
| 5 | Fortress | 70 ms |
| 6 | Final Lock | 60 ms |

A ball starts attached to the seven-cell paddle. Serve it with Space after
entry, each missed ball or a new stage. The ball rebounds off the roof and
side walls. Near-center paddle returns take a steep angle; an outer edge
produces a sharper horizontal return. Missing the paddle costs one life.
Start with three lives, up to five through pickups.

| Glyph | Brick or power-up |
| --- | --- |
| # | Ordinary, one hit remaining |
| 2 / 3 | Reinforced, two or three hits remaining |
| W | Wide paddle: 11 cells for 100 active ticks |
| S | Slow ball: frame interval increases 50% for 100 active ticks |
| + | Extra life, capped at five |
| P | Piercing ball: destroys reinforced bricks in one contact and passes through for 100 active ticks |

Power-up bricks release a falling pickup on destruction. Catch it with the
paddle before it leaves the arena. Pickups advance one row every two active
ticks; effects refresh their duration rather than stack. There are at most
eight simultaneous pickups. A missed ball or advancing a stage resets
temporary effects and drops. Pausing freezes physics and effect timers,
but the session deadline still applies.

All bricks must be removed to advance, including reinforced ones. Clearing
stage six ends the campaign in victory; losing all lives ends it in defeat.

## Controls

| Key | Action |
| --- | --- |
| A / H / 4 / ← | Move left |
| D / L / 6 / → | Move right |
| Space | Serve |
| P | Pause/resume while playing |
| Q / Ctrl-C | Leave at any time |

Individual keypresses, CSI/SS3 arrows, and standard numeric keypad directions
are accepted, including SS3 application keypad 4/6. Movement is coalesced to
one two-cell shift per simulation tick. Enter is unnecessary. The shared
terminal layer restores the PTY upon a clean exit.

## Scoring and isolation

- 10 points per brick impact, plus 40 when a brick is destroyed.
- 100 points per caught power-up.
- 250 times the stage number on clearing a stage.
- 1,000 extra points on finishing the campaign.

Every connection owns its own game state; no multiplayer or resumable saves
are required for this title. The existing score recorder stores the best
`brute-force-bricks` score, reached stage, duration and outcome independently
in the existing database. No schema migration or reset of prior games is
needed. On victory and defeat, the session closes using the existing
fictional access-denied convention; game completion does not affect real
SSH authentication.

```sh
./highscores.sh brute-force-bricks
```

The adapter adds no networking, filesystem access beyond the shared score
recorder, external process invocation, or shell access. Game arrays and the
input/output queues are bounded; physics consumes at most one step per
frame and at most 64 input bytes. An entire game, including serving and
pause time, is limited to 30 minutes. The existing collective 10% CPU
configuration and container restrictions are unchanged.

## Test instructions

```sh
cargo test --locked
cargo build --release --locked
target/release/fail2play --today
python3 tests/test_brute_force_bricks_pty.py --complete
python3 tests/test_live_keypress.py
python3 tests/test_rotation.py
python3 tests/test_game_scores.py
sh tests/test_cpu_quota.sh
```

For an isolated Docker SSH test:

```sh
export FAIL2PLAY_SCORE_VOLUME=fail2play_bricks_test
./start.sh
docker compose exec -T fail2play /usr/local/bin/fail2play --today
python3 tests/test_brute_force_bricks_pty.py --ssh --complete
python3 tests/test_live_keypress.py --ssh brute-force-bricks
./highscores.sh brute-force-bricks
docker compose down
unset FAIL2PLAY_SCORE_VOLUME
```

The test suite includes deterministic full-campaign play using only legal
paddle movement and ball serves, wall reflection, multi-hit bricks, real
pickup collection and expiration, stage completion, life-loss transitions,
bounded input and frame output, and independent high-score records.
The branch pins Brute Force Bricks for SSH testing; UTC rotation remains
available by enabling validated game IDs in `rotation.conf`.

## Validation checklist

- [x] Original stage layouts, progressively increasing total brick hit points
  and frame speed.
- [x] Real physics, brick damage, bonus drops, catches, effect expiry,
  stage progression, life loss, pause and bounded state unit tests.
- [x] Complete six-stage simulated campaign through legal paddle actions:
  278 simulated seconds, 14,740 points; no injected stage clears.
- [x] Release build, committed default game selection and all 113 Rust tests.
- [x] Actual local PTY: keypress movement, serve, brick hit, pause/resume,
  complete three-life defeat, immediate Ctrl-C, abrupt hangup, terminal
  restoration and independent high-score/depth/outcome records.
- [ ] Docker SSH validation and measured collective CPU/memory/PID limits.
- [ ] Extended human balance playtests and varied terminal dimensions.
- [ ] Stable merge after branch validation.

The game targets an 80x24 terminal and one difficulty curve. It has no
networked multiplayer, persistent in-progress saves or in-session rematch.
Real frame timing may slow under container CPU contention.
