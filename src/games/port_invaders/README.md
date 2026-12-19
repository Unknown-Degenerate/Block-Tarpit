# Port Invaders — v0.16.0 preview

Original Rust terminal formation shooter, built independently for
Fail2Play; no imported game layouts, engine, graphics, music or artwork.

## Campaign

Clear 18 waves in three regions (Perimeter, Relay Belt, Core Network).
Each formation sweeps horizontally, reverses at a boundary and descends.
Later waves have additional rows, irregular gaps, faster movement and
more enemy firing. Three high-HP cores appear on waves 6, 12 and 18,
with armored escorts.

| Glyph | Enemy | Points |
|---|---|---:|
| v | Scout, one hit | 50 |
| H/h | Armored guard, two hits | 100 |
| r | Relay, spreads hostile shots | 150 |
| O | Network core, multiple hits | 800 |

One ship (^), three lives, vertical lasers (|), hostile projectiles (!).
The defensive pulse (E) destroys hostile shots within four columns of
the ship. One charge per normal wave and two per core wave.
A projectile hit costs a life and grants brief recovery. A formation
breach costs a life and makes surviving enemies regroup without resetting
their damage or awarding duplicate kill rewards. The end-of-wave bonus is
200 × wave number. Zero lives or completion ends the decoy session;
neither grants actual access.

## Controls

| Key | Action |
|---|---|
| A/H/4/Left | Move left |
| D/L/6/Right | Move right |
| Space/F/W/8 | Fire |
| E | Defensive pulse |
| Q/Ctrl-C | Quit |

Immediate keypress input, no Enter. The model advances every 100 ms,
accepts at most one movement, one firing request and one pulse request
per tick, and bounds the number of friendly and hostile bullets.
Fire has a three-tick cooldown. This is a single-player adapter;
independent scores use the existing per-game SQLite table (depth = waves
cleared). Sessions last at most 30 minutes or five minutes without input.

## Testing

```sh
cargo test --locked
cargo build --release --locked
target/release/fail2play --game port-invaders
python3 tests/test_port_invaders_pty.py
python3 tests/test_live_keypress.py
target/release/fail2play --benchmark port-invaders --bots 32 --seconds 60
```

After building the isolated container with this game's rotation:

```sh
./start.sh
ssh -tt -p 2222 visitor@127.0.0.1
python3 tests/test_live_keypress.py --ssh port-invaders
./highscores.sh port-invaders
```

## Status and limitations

- Implemented: generated formations, three regions and core fights,
  immediate controls, lives, projectile limits, pulse, score persistence,
  independent adapter, UTC dispatch and operator bot benchmarks.
- Verified locally: eight complete bot campaigns through all 18 waves,
  149 passing Rust tests across the catalogue (four ignored by default),
  release build, local PTY movement/firing/pulse/quit, independent score
  persistence and six sequential three-bot benchmark reports.
- Pending: human difficulty balance, real Docker SSH tests, whole-service
  CPU/memory verification and stable integration.
- No multiplayer or persistent campaign save by design. The renderer fits
  an ordinary 80 × 24 terminal. The bot uses the same movement, pulse and
  fire actions as the player; it does not damage enemies directly.
