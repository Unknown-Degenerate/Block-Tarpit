# Fail2Play — Packet Paddle

**v0.12.0 preview · `games/packet-paddle`**

Packet Paddle is an original, real-time terminal paddle game inside Fail2Play.
Return packets past the opposing paddle and win a seven-point match. Play
against a local AI or challenge another SSH player in a shared arena.

## Play locally

```sh
cargo build --release --locked
cargo run --release --locked -- --game packet-paddle
```

Choose `1` for solo versus AI or `2` for multiplayer matchmaking.

| Key | Action |
| --- | --- |
| W / K / 8 / ↑ | Move paddle up |
| S / J / 2 / ↓ | Move paddle down |
| Q / Ctrl-C | Quit immediately |

Hit near the paddle's upper or lower edge to steer the packet; a center
return sends it straight across. First to seven points wins. Your score
includes points, successful returns and a match-win bonus. Menus and
movement use individual keypresses, without Enter.

## SSH deployment

The development branch pins the daily roster to Packet Paddle. Rebuild the
existing container and connect:

```sh
./start.sh
docker compose exec -T fail2play /usr/local/bin/fail2play --today
ssh -tt -p 2222 visitor@127.0.0.1
```

Open two sessions and press `2` in each to start a shared duel. Three
connections form one duel and one waiting player; four form two separate
duels. Leaving a duel closes only that arena. Matchmaking state is temporary;
the per-game high scores persist in the existing score volume.

To restore UTC daily rotation, enable the desired validated IDs in
`rotation.conf` and rebuild. Rebuilding may disconnect current sessions.
No game completion grants real access.

## Tests and scores

```sh
cargo test --locked
cargo build --release --locked
python3 tests/test_packet_paddle_pty.py --complete
python3 tests/test_live_keypress.py
./highscores.sh packet-paddle
```

Actual Docker SSH and collective resource measurements remain deployment
checks. See the [Packet Paddle adapter README](src/games/packet_paddle/README.md)
for rules, test details, isolation and limitations.

## Other games

- [NetHack](src/games/nethack/README.md)
- [The Depths](src/games/the_depths/README.md)
- [The Counter](src/games/the_counter/README.md)
- [Rogue Access](src/games/rogue_access/README.md)
- [Block-Tarpit](src/games/block_tarpit/README.md)
- [Implementation roadmap](docs/ROADMAP.md)
