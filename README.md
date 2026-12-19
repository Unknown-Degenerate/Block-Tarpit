# Fail2Play — Local bot load testing

This branch adds sequential CPU reports for four non-roguelike games and
the expanded Brute Force Bricks original campaign. See
[benchmark instructions](docs/BOT-BENCHMARK.md). Block-Tarpit supports
defensive local bots and superhuman-play protection, separate from
authentication. Watch a local exhibition:
```sh
FAIL2PLAY_BOT_DUEL="hunter seer" BOT_KEY_MS=45 target/release/fail2play --game block-tarpit
```

**v0.14.0 preview · games/local-bot-loadtest**

An original falling-block terminal game on an isolated SSH honeypot.
The 10-column, 20-row well displays its bottom 16 rows, retaining the four
hidden rows for collision, line clears and multiplayer garbage. The terminal
header is always **ACCESS VERIFICATION**. Completing the fictional 2,000-line
challenge closes the session; it grants no real access.

## Play and test

```sh
cargo build --release --locked
target/release/fail2play --game block-tarpit
```

| Key | Action |
| --- | --- |
| A / D | Move |
| W | Rotate |
| S | Soft drop |
| X | Hard drop |
| Q / Ctrl-C | Quit |

The game supports automatic two-player duels, in-game ADH-D-DoS garbage,
special formations every fourth quad, and double scoring during a duel.
Sustained exceptional play can trigger five escalating local defensive
opponents, followed by a master opponent if the player survives and
continues exceptional play. These are gameplay mechanics, never an
authentication decision or a real network attack.

## Deployment

```sh
./start.sh
docker compose exec -T fail2play /usr/local/bin/fail2play --today
ssh -tt -p 2222 visitor@127.0.0.1
```

This branch is pinned to Block-Tarpit for validation. Enable the validated
game IDs in `rotation.conf` to restore daily UTC rotation. Keep the existing
score volume. Rebuilding disconnects active sessions.

## Validation and scores

```sh
cargo test --locked
cargo build --release --locked
python3 tests/test_live_keypress.py
python3 tests/test_match_db.py
python3 tests/test_garbage_formations.py
./highscores.sh block-tarpit
# After starting the isolated SSH service:
python3 tests/test_live_keypress.py --ssh block-tarpit
python3 tests/test_duel_ssh.py
```

See the [Block-Tarpit README](src/games/block_tarpit/README.md) for the
detailed mechanics, bot wave rules, formations and remaining validation.

## Local CPU bot benchmarks

```sh
cargo build --release --locked
target/release/fail2play --benchmark all --bots 8 --seconds 60
```

All four non-roguelikes are tested sequentially (or name one game instead
of `all`). The report records measured CPU time, requested/active bots and
game workload. The test uses temporary rooms and never changes high scores.
See [local bot benchmarking](docs/BOT-BENCHMARK.md) for server commands,
resource limits and report interpretation.

Brute Force Bricks now has 24 original stages, a moving shielded Sentinel
boss, and two charge/laser powers. See its [game README](src/games/brute_force_bricks/README.md).

## Other implemented games

- [Rogue Access](src/games/rogue_access/README.md)
- [The Counter](src/games/the_counter/README.md)
- [The Depths](src/games/the_depths/README.md)
- [NetHack](src/games/nethack/README.md)
- [Packet Paddle](src/games/packet_paddle/README.md)
- [Brute Force Bricks](src/games/brute_force_bricks/README.md)
- [Roadmap and release gates](docs/ROADMAP.md)
