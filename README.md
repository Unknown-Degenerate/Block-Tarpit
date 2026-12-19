# Fail2Play — Packet Crossing

**Branch release: v0.15.1 preview · `games/packet-crossing`**

36 stages in six chapters: roads, canals, drifting rafts, dividers, irregular convoys and a narrow final gate. 512 seeded complete bot campaigns passed the model stress test.

[Detailed gameplay, controls, scoring and validation](src/games/packet_crossing/README.md).
Human balance and real Docker SSH validation remain pending.

**v0.15.1 preview · games/packet-crossing**

An isolated SSH arcade honeypot with an original traffic-avoidance game:
navigate 36 increasingly difficult crossings through six chapters of road
traffic, moving rafts, shifting currents and narrow dividers. Reach the
destination gate and use relay checkpoints to conserve three lives. Completing the fictional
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

## Block-Tarpit bots and superhuman-play protection

Block-Tarpit supports human duels, defensive bot opponents, five escalating
waves and a final master opponent. Superhuman-play protection operates
inside the game and never changes real SSH access or interrupts a human
duel. Operators can watch bot battles; see the
[Block-Tarpit README](src/games/block_tarpit/README.md).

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
Earlier benchmark results apply to their measured versions; retest the
expanded campaign under the deployment quota.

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
