# Fail2Play — Brute Force Bricks

**v0.13.0 preview · `games/brute-force-bricks`**

Brute Force Bricks is an original, single-player terminal brick-breaking
campaign. Clear six increasingly difficult stages, aim rebounds with the paddle,
break reinforced bricks and catch falling power-ups. High scores are retained
independently of other Fail2Play games.

## Play locally

```sh
cargo build --release --locked
cargo run --release --locked -- --game brute-force-bricks
```

| Key | Action |
| --- | --- |
| A / H / 4 / ← | Move paddle left |
| D / L / 6 / → | Move paddle right |
| Space | Serve the ball after starting, losing a life or advancing a stage |
| P | Pause or resume |
| Q / Ctrl-C | Exit immediately |

You start with three lives. Hit away from the center of the paddle to steer
the ball at a sharper angle. Ordinary bricks require one hit; reinforced
bricks require two or three. Catch falling **W** (wide paddle), **S** (slower
ball), **+** (extra life) and **P** (piercing ball) with the paddle.
Every brick cleared advances progress; clearing the board unlocks the next
stage. No key requires Enter.

## SSH deployment

The development branch pins the daily game to Brute Force Bricks. Rebuild
the existing service and connect:

```sh
./start.sh
docker compose exec -T fail2play /usr/local/bin/fail2play --today
ssh -tt -p 2222 visitor@127.0.0.1
```

To restore UTC daily rotation, enable the desired validated IDs in
`rotation.conf` and rebuild. Rebuilding can disconnect current sessions.
No game completion grants real SSH access.

## Tests and high scores

```sh
cargo test --locked
cargo build --release --locked
python3 tests/test_brute_force_bricks_pty.py --complete
python3 tests/test_live_keypress.py
./highscores.sh brute-force-bricks
```

The [adapter README](src/games/brute_force_bricks/README.md) documents
original level designs, scoring, validation and remaining release gates.

## Other games

- [Packet Paddle](src/games/packet_paddle/README.md)
- [NetHack](src/games/nethack/README.md)
- [The Depths](src/games/the_depths/README.md)
- [The Counter](src/games/the_counter/README.md)
- [Rogue Access](src/games/rogue_access/README.md)
- [Block-Tarpit](src/games/block_tarpit/README.md)
- [Implementation roadmap](docs/ROADMAP.md)
