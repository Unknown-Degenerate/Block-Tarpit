# Packet Crossing

Original Rust traffic-avoidance game for Fail2Play, v0.15.0 preview.
No third-party game layouts, artwork, audio or engine code are used.

## Mechanics

Guide your packet (@) through twelve 33 × 15 crossings. Moving traffic
(< and >) occupies alternating lanes; seek the gaps. The start row,
middle relay (=), and destination row are safe. The three-cell gate (G)
changes position between stages. Contact with traffic, including traffic
that moves into a stationary packet, costs a life. Reach the relay to
respawn there for the rest of the stage; otherwise respawn at the start.
Traffic becomes faster and denser as the stage number increases.

Three lives; 10 points per newly reached northern row in a stage, so
repeating earlier progress after a collision cannot farm points.
Each delivery awards 100 + 50 × stage points and advances automatically.
Twelve deliveries finish the challenge; zero lives ends it. Neither
outcome grants actual access.

## Controls

| Key | Action |
|---|---|
| W / K / Up / 8 | Move up |
| S / J / Down / 2 | Move down |
| A / H / Left / 4 | Move left |
| D / L / Right / 6 | Move right |
| Space / . / 5 | Wait |
| Q / Ctrl-C | Exit |

No Enter required. Traffic advances every 100 ms whether or not movement
is requested. A frame accepts at most one movement, with bounded input
processing. CSI and SS3 arrows/keypad sequences are supported.
A session lasts at most 30 minutes or five minutes without actions.
The game is single-player: each session has independent lanes and progress.
Persistent high scores use the existing per-game SQLite table
(`packet-crossing`, depth = delivered packets), not a new schema.

## Play, test and watch

```sh
cargo test --locked
cargo build --release --locked
target/release/fail2play --game packet-crossing
python3 tests/test_packet_crossing_pty.py
python3 tests/test_live_keypress.py
python3 tests/test_bot_benchmark.py
```

The standalone bot load test uses deterministic bounded time-expanded
search through legal traffic positions and the same model and renderer
as a human session. No score writes, SSH transport or actual room sharing.

```sh
target/release/fail2play --benchmark packet-crossing --bots 32 --seconds 60
./start.sh
ssh -tt -p 2222 visitor@127.0.0.1
python3 tests/test_live_keypress.py --ssh packet-crossing
./highscores.sh packet-crossing
```

## Validation and limitations

- Implemented: original generated traffic patterns, progression, scoring,
  relay and life handling, collision checks, raw-terminal movement,
  independent high score registration, scheduled dispatcher, operator bots.
- Automated tests cover bounds, collision before and after traffic moves,
  checkpoint and nonrepeated scoring, legal complete bot campaigns,
  immediate PTY input and persistent per-game scores.
- Verified locally: 132 Rust tests passed (3 existing ignored tests);
  eight complete seeded bot campaigns with all lives retained; release build;
  seven-game immediate-key PTY suite; score persistence and non-PTY quit;
  five sequential three-bot CPU reports with zero worker errors.
  A separate 32-bot, 10-second local run used 0.145 CPU seconds
  (1.45% of one logical core, 0.161% of the test host capacity),
  with all 32 workers active and no errors. This excludes SSH transport.
- Pending: full Docker SSH execution and confinement, simultaneous real SSH
  sessions, measured CPU under the deployment quota, and human play balance.
- No multiplayer or persistent campaign saves by design.
- Terminal output designed for 80 × 24; very small terminals may scroll.
- This branch is pinned to Packet Crossing; restore the full UTC rotation
  only after each game is validated.
