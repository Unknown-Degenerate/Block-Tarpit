# Fail2Play — Packet Crossing

**v0.15.0 preview · games/packet-crossing**

An isolated SSH arcade honeypot with an original traffic-avoidance game:
navigate 12 increasingly difficult crossings, reach the destination gate
and use relay checkpoints to conserve three lives. Completing the fictional
challenge grants no real access.

## Play and validate

```sh
cargo test --locked
cargo build --release --locked
target/release/fail2play --game packet-crossing
python3 tests/test_packet_crossing_pty.py
python3 tests/test_live_keypress.py
```

Use WASD, HJKL, arrows or numeric keypad to move, Space to wait,
and Q or Ctrl-C to exit. Every action works without Enter.

```sh
./start.sh
ssh -tt -p 2222 visitor@127.0.0.1
python3 tests/test_live_keypress.py --ssh packet-crossing
./highscores.sh packet-crossing
```

This development branch pins Packet Crossing in the UTC rotation.
Keep the existing score volume and shared 10% host CPU cap.

## Operator-only bots

```sh
# Watch Block-Tarpit hunter vs seer
FAIL2PLAY_BOT_DUEL="hunter seer" BOT_KEY_MS=45 target/release/fail2play --game block-tarpit
# Benchmark the new game or all five non-roguelikes sequentially
target/release/fail2play --benchmark packet-crossing --bots 16 --seconds 60
target/release/fail2play --benchmark all --bots 16 --seconds 60
```

Reports include bot counts, process CPU, wall time and activity. No production
scores or rooms are changed. See [benchmark details](docs/BOT-BENCHMARK.md).
Prior v0.14.0 bot measurements do not include Packet Crossing.

## Games and roadmap

- [Block-Tarpit](src/games/block_tarpit/README.md)
- [Rogue Access](src/games/rogue_access/README.md)
- [The Counter](src/games/the_counter/README.md)
- [The Depths](src/games/the_depths/README.md)
- [NetHack](src/games/nethack/README.md)
- [Packet Paddle](src/games/packet_paddle/README.md)
- [Brute Force Bricks](src/games/brute_force_bricks/README.md)
- [Packet Crossing](src/games/packet_crossing/README.md)
- [Roadmap and release gates](docs/ROADMAP.md)

Next: Port Invaders, after Packet Crossing validation.
