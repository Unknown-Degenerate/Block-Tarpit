# Fail2Play — The Depths

**Branch release: v0.10.1 preview · `games/the-depths`**

Persistent shared dungeon for up to eight players, inventory and ration use, pet feeding, combat, loot and locked exit.

[Detailed gameplay, controls, scoring and validation](src/games/the_depths/README.md).
Human balance and full-service resource validation remain pending.

**v0.10.1 preview · `games/the-depths`**

An original, persistent multiplayer terminal roguelike. Up to eight players
share a procedurally generated dungeon: explore, find supplies and equipment,
fight creatures, feed the roaming pet, unlock the gate and reach the exit.
The world survives disconnects; dead characters leave loot for others.

## Play locally

```sh
cargo build --release --locked
cargo run --release --locked -- --game the-depths
```

Open multiple terminals in this repository to join the shared dungeon.

| Key | Action |
| --- | --- |
| WASD / HJKL | Move or attack |
| G | Pick up items |
| I | Inventory |
| 1 / E | Eat a ration in inventory |
| 2 / F | Feed the adjacent pet in inventory |
| Esc / I | Close inventory |
| E / F | Eat / feed directly |
| . | Wait |
| ? | Player and corpse list |
| > | Complete expedition at the exit |
| Q / Ctrl-C | Disconnect |

Every control responds to a single keypress. Food restores hunger and health;
feeding transfers pet ownership to the last feeder. The shared locked gate
opens with a key, and exit completion awards points without granting shell access.

## State and scoring

The shared world uses a separate SQLite database (`depths.sqlite3` locally,
`/data/depths.sqlite3` in Docker). Movement, pickups and membership are
transactional. Defeated enemies award 10 points, unlocking the gate awards
5, and completing an expedition awards 25. Older games and scores are retained.

```sh
./highscores.sh the-depths
```

## SSH test deployment

Follow the disposable-volume instructions in the [game README](src/games/the_depths/README.md).
The default UTC rotation is intentionally unchanged. The SSH honeypot uses an
isolated service and a collective CPU budget of 10% of host capacity;
do not replace the host's legitimate SSH service.

## Validation

```sh
cargo test --locked
cargo build --release --locked
python3 tests/test_depths_schema.py
python3 tests/test_depths_multiplayer.py
python3 tests/test_live_keypress.py
```

The v0.10.1 preview passed 81 Rust tests, including 128 seeded expedition
simulations, and compiled local multiplayer, inventory, pet, exit and
permadeath checks. A player confirmed the revised game works. Docker SSH,
resource-limit measurements, richer equipment and multi-floor progression
remain outstanding. The current preview is deliberately a single-floor game.

## Documentation

- [The Depths: mechanics, testing and limitations](src/games/the_depths/README.md)
- [Project roadmap](docs/ROADMAP.md)
- [The Counter](src/games/the_counter/README.md)
- [Rogue Access](src/games/rogue_access/README.md)
- [Block-Tarpit](src/games/block_tarpit/README.md)
- [SSH keys only](docs/SSH-KEYS-ONLY.md)
- [SSH three failures](docs/SSH-THREE-FAILURES.md)

The Depths uses original game code and layouts. No game assets were copied.
