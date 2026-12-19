# Packet Paddle — v0.12.0 preview

An independent, original Rust adapter for a terminal paddle arcade. No
third-party game code, levels, images, sound or other assets are imported.

## Gameplay

- The arena is 36 columns by 14 rows, with a five-cell paddle on each side.
- Choose **1** for solo play against a deliberately imperfect AI; **2** joins
  the multiplayer queue.
- A packet moves one horizontal cell and up to one vertical cell per tick
  (nominal 100 ms). It reflects from the upper/lower arena walls.
- Paddle displacement is two cells per accepted movement action, clamped
  to the arena. A center hit redirects the packet straight; upper/lower
  hits steer it toward that edge. Missing a packet awards the other player
  a point and starts an eight-tick serve countdown.
- First to seven wins. The next serve travels toward the conceding player.
  Each match ends automatically on victory or defeat, or when a player
  disconnects. No game grants real SSH access.
- The AI moves one cell every third tick toward the predicted impact with bounded
  periodic aiming errors, or returns toward center while the packet travels away.
  An idle player loses; anticipating rebounds can beat the AI.

## Controls

| Key | Function |
| --- | --- |
| 1 | Solo match from the mode menu |
| 2 | Join the multiplayer queue from the mode menu |
| W / K / 8 / up arrow | Move up during a match |
| S / J / 2 / down arrow | Move down during a match |
| Q or Ctrl-C | Exit from any screen |

The controls accept individual keypresses. Both common arrow escape formats
(CSI and SS3) are decoded. Direction input is coalesced to one movement per
step; Enter is not needed. The shared terminal layer restores the PTY on exit.

## Multiplayer and scoring

Each queue entrant has an internal room ID and a left/right side, not a
public IP address. The oldest live waiting player receives the next
entrant. Two players share one authoritative game; four form two isolated
pairs. The transactional SQLite state is stored in
`/run/tarpit/paddle.sqlite3` in the deployed container (local fallback
`paddle.sqlite3`, operator override `TARPIT_PADDLE_DB`).

Both players read the same ball, paddles, points and rally. A single
transaction updates a move and advances at most one simulation tick per
deadline, regardless of which player polls. Slow sessions do not catch up
with unbounded tick bursts. Rows are validated, room IDs are not reused,
and stale players expire after 15 seconds. A departed or completed duel
cannot be re-paired, and its final state is retained until the remaining
player leaves. Up to 16 rooms can exist at once. A ten-minute queue timeout
and 30-minute match timeout bound inactive sessions.

Points are 100 per goal, 5 per successful return, and a 250-point win bonus.
Scores are stored under `packet-paddle` in the existing `game_high_score`
table; solo and duel scores use the same formula and scoreboard. Losses use
the existing `dead` outcome label, wins `cleared`, and ordinary departures
`quit` or `disconnect`. No database migration or legacy score reset is
required. Game depth is zero.

```sh
./highscores.sh packet-paddle
```

## Validation

Local Linux:

```sh
cargo test --locked
cargo build --release --locked
target/release/fail2play --today
python3 tests/test_packet_paddle_pty.py --complete
python3 tests/test_live_keypress.py
python3 tests/test_rotation.py
python3 tests/test_game_scores.py
sh tests/test_cpu_quota.sh
```

Disposable Docker SSH endpoint (use a separate score volume):

```sh
export FAIL2PLAY_SCORE_VOLUME=fail2play_packet_paddle_test
./start.sh
docker compose exec -T fail2play /usr/local/bin/fail2play --today
python3 tests/test_packet_paddle_pty.py --ssh
python3 tests/test_live_keypress.py --ssh packet-paddle
./highscores.sh packet-paddle
docker compose down
unset FAIL2PLAY_SCORE_VOLUME
```

The default branch rotation selects Packet Paddle. Other game IDs remain
available via the existing operator override and UTC rotation. CI uses the
committed roster for the Packet Paddle SSH job and temporarily selects each
other game for its own SSH tests.

## Checklist and limitations

- [x] Independent original deterministic engine and bounded render frames.
- [x] Paddle bounds, reflection, steering, serve countdown, scoring and
  winner logic tested, including complete idle-loss and skilled-win AI matches.
- [x] Transactional arena pairing, shared tick, two/three/four entrants,
  movement rate, room ceiling, stale cleanup, non-retargeting and final
  snapshot retention tested.
- [x] Local real PTY: solo, keypad and arrow presses without Return, ball
  movement, simultaneous shared duels, graceful quit, PTY restoration,
  score persistence, untouched legacy scores and room cleanup.
- [x] Complete idle solo match through the real PTY ends after seven AI points,
  saves the loss and restores the terminal.
- [x] Rust test suite (101 passed), release compilation and default selection.
- [ ] Real Docker SSH, abrupt disconnect under load, external confinement
  and measured collective 10% host CPU ceiling (not available here).
- [ ] Extended human-versus-AI and human-versus-human balance and latency
  playtests; the AI has only one difficulty.
- [ ] Stable integration after branch validation.

The existing 10% collective CPU configuration, memory, PIDs and SSH
isolation are unchanged. The arena has no socket, shell escape, or
arbitrary command interface; the game runs inside the same bounded
session environment. Timing can slow under CPU or SQLite contention.
Room state is ephemeral, and unfinished games cannot be resumed after
disconnect or container restart. No rematch or spectator mode yet.

## Operator CPU load test

```sh
target/release/fail2play --benchmark packet-paddle --bots 8 --seconds 60
```

See [local bot benchmarking](../../../docs/BOT-BENCHMARK.md) for private test rooms,
per-game CPU reports and Docker resource limits.
