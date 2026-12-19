# Fail2Play — Angband

**v0.18.1 preview · games/angband**

An isolated SSH arcade honeypot. This branch adds the pinned upstream Angband
terminal adapter alongside Brogue CE. Completing a game does not grant real access.

See [Angband controls, build and validation](src/games/angband/README.md).
The branch pins Angband in the test roster.
Native engine build and live SSH validation are still pending.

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
- [Brogue CE](src/games/brogue_ce/README.md)
- [Angband](src/games/angband/README.md)
- [Roadmap and release gates](docs/ROADMAP.md)

Next: validate the eleven-game roster and integrate reviewed branches into main.

The adapter now sets explicit private directories to fix the upstream
`Cannot create /Angband` startup error. Rebuild Rust and retest native startup.
