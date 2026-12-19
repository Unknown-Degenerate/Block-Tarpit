# Fail2Play — Brute Force Bricks

**Branch release: v0.13.1 preview · `games/brute-force-bricks`**

Six repeating layouts, armor, steel, multiball, glide and combos. The expanded original 24-layout Sentinel campaign and charge/laser controls are available in the later [v0.14.0 benchmark branch](https://github.com/Unknown-Degenerate/Fail2Play/tree/games/local-bot-loadtest), not this older preview.

[Detailed gameplay, controls, scoring and validation](src/games/brute_force_bricks/README.md).
Full human campaign and resource testing remain pending.

**v0.13.1 preview · `games/brute-force-bricks`**

Brute Force Bricks is an original single-player terminal arcade game with
six repeating, increasingly armored layouts, smooth collision physics,
steel bricks, combo scoring, multiball and four falling power-ups.
Independent high scores are retained.

## Play locally

```sh
cargo build --release --locked
target/release/fail2play --game brute-force-bricks
```

A/H/4/← and D/L/6/→ move; Space/↑ serves; G toggles glide; S/↓
stops; P pauses; Q/Ctrl-C exits. No Enter is required. Destroy damageable
bricks to advance, catch W (wide), S (slow), M (multiball) and + (life).
Steel is indestructible. See the [game README](src/games/brute_force_bricks/README.md).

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
