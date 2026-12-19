# Fail2Play — Port Invaders

**v0.16.3 preview · games/port-invaders**

An isolated SSH arcade honeypot. Port Invaders is an original terminal
formation shooter: clear 30 waves across three regions, including three
wide motherships and three command-and-control bosses. Explosive and
homing projectiles, cloaked enemies, diving repair couriers, persistent
destructible shields and animated
terminal sprites, progressive fleet acceleration and a bounded laser
recharge reward deliberate play. Completing any
challenge closes the session and grants no real access.

## Play and validate

```sh
cargo test --locked
cargo build --release --locked
target/release/fail2play --game port-invaders
python3 tests/test_port_invaders_pty.py
python3 tests/test_live_keypress.py
```

A/D, H/L, arrows or numeric keypad move the ship; hold Space for
auto-fire (F for individual shots);
E activates a limited defensive pulse; Q/Ctrl-C disconnects. No Enter.
The [Port Invaders game README](src/games/port_invaders/README.md)
describes the mechanics, scoring and release gates.

```sh
./start.sh
ssh -tt -p 2222 visitor@127.0.0.1
./highscores.sh port-invaders
python3 tests/test_live_keypress.py --ssh port-invaders
```

This preview pins Port Invaders in the UTC schedule. Preserve the
persistent high-score volume and the ten-percent collective CPU quota.

## Block-Tarpit update

A four-or-more-row clear now triggers recursive gravity. Connected
surviving fragments fall, additional completed rows clear, and every
cleared row counts toward the milestone and score. The displayed
2000-row milestone never stops the game. Smaller clears use
ordinary gravity. Clears of five or more rows always send a special of
the same height; only exact quads advance the four-quad cycle. W rotates
clockwise; Z rotates counterclockwise. The existing human duels, defensive bots and
superhuman-play protection remain, including escalating bot opponents
and a master challenge. A separate survivor pilot and 11-configuration
[bot lab](docs/BLOCK-TARPIT-BOT-LAB.md) support operator endurance evaluation.
See the [Block-Tarpit README](src/games/block_tarpit/README.md).

```sh
FAIL2PLAY_BOT_DUEL="hunter seer" BOT_KEY_MS=45 target/release/fail2play --game block-tarpit
target/release/fail2play --benchmark port-invaders --bots 32 --seconds 60
target/release/fail2play --benchmark all --bots 16 --seconds 60
```

Benchmarks run the six non-roguelikes sequentially with isolated rooms
and no production score writes. See [benchmark details](docs/BOT-BENCHMARK.md).

## Implemented games

- [Block-Tarpit](src/games/block_tarpit/README.md)
- [Rogue Access](src/games/rogue_access/README.md)
- [The Counter](src/games/the_counter/README.md)
- [The Depths](src/games/the_depths/README.md)
- [NetHack](src/games/nethack/README.md)
- [Packet Paddle](src/games/packet_paddle/README.md)
- [Brute Force Bricks](src/games/brute_force_bricks/README.md)
- [Packet Crossing](src/games/packet_crossing/README.md)
- [Port Invaders](src/games/port_invaders/README.md)
- [Roadmap and release gates](docs/ROADMAP.md)

Next: Brogue CE, after validation.
