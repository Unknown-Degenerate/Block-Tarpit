# Fail2Play — NetHack

**Branch release: v0.11.3 preview · `games/nethack`**

Upstream 3.6.7 tty engine, isolated sessions, first-connection character creation, keypad and vi movement.

[Detailed gameplay, controls, scoring and validation](src/games/nethack/README.md).
Actual container confinement and extended human play remain release gates.

**v0.11.3 preview · `games/nethack`**

The genuine upstream NetHack 3.6.7 terminal dungeon crawler, integrated as the
fifth independent game in Fail2Play. Explore procedurally generated levels,
fight monsters, collect and identify items, and attempt the original quest
for the Amulet of Yendor. This is not a remake of NetHack.

## Play locally (Linux)

Install development dependencies on Debian/Ubuntu/Mint:

```sh
sudo apt install build-essential bison flex patch libncurses-dev ncurses-base curl ca-certificates bubblewrap
./scripts/build-nethack.sh
cargo build --release --locked
cargo run --release --locked -- --game nethack
```

Each fresh connection displays **Kill the Wizard of Yendor to gain access**.
Press Space to begin (Q or Ctrl-C quits), then enter your
character name and press Return, then press `n` to choose your role, race,
gender and alignment, or `a` to start with random choices. Character menus
accept single keys. Arrow keys, numeric keypad and native vi keys remain
immediate; free-text prompts and some multiple-selection dialogs use Return.

| Key | Action |
| --- | --- |
| ↑ ↓ ← → / k j h l / 8 2 4 6 | Move north, south, west, east |
| y u b n / 7 9 1 3 | Move diagonally |
| . / 5 | Wait |
| 0 then number then command | Repeat a command |
| i | Inventory |
| , | Pick up |
| e | Eat |
| > / < | Descend / ascend |
| ? | Help |
| #quit then Return, y | End the expedition and record the native score |
| Ctrl-C | Close the session immediately |

WASD is intentionally not remapped: NetHack uses w/a/s/d for wield, apply,
search and drop. Press Space when a native `--More--` prompt appears.
The keypad works with Num Lock on; both cursor escape formats are supported.
Rebuild the NetHack engine when upgrading from v0.11.0.

Defeating the Wizard is the fictional access challenge; it does not grant
real SSH authentication or shell access. NetHack’s original quest is unchanged.
No completion grants real shell access. Every session has a private dungeon,
save space and native score log; the original game's multiplayer bones files
are not shared. Native points and maximum depth are recorded separately from
the other Fail2Play games.

## Testing and deployment

```sh
cargo test --locked
python3 tests/test_live_keypress.py
python3 tests/test_nethack_sandbox.py
python3 tests/test_nethack_pty.py
```

This development branch pins the rotation to NetHack so a plain SSH login
starts the current game. Rebuild the service after changing the checkout or
rotation file:

```sh
./start.sh
docker compose exec -T fail2play /usr/local/bin/fail2play --today
ssh -tt -p 2222 visitor@127.0.0.1
```

List multiple validated game IDs in `rotation.conf` and rebuild to restore UTC
daily rotation. The SSH service and shared CPU quota are unchanged.
NetHack requires working Linux confinement; if neither Landlock ABI 3+ nor the
unprivileged Bubblewrap sandbox can start, the session fails closed.
See [the NetHack adapter README](src/games/nethack/README.md) for the complete
setup, upstream license and disposable SSH validation commands.

## Other branches

- [The Depths](src/games/the_depths/README.md)
- [The Counter](src/games/the_counter/README.md)
- [Rogue Access](src/games/rogue_access/README.md)
- [Block-Tarpit](src/games/block_tarpit/README.md)
- [Roadmap](docs/ROADMAP.md)

## License

NetHack is distributed under the
[NetHack General Public License](https://www.nethack.org/common/license.html).
The original source, complete modified source, notices and build instructions
accompany the separately built engine. Fail2Play uses its independent Rust
adapter and does not link NetHack source into the Rust executable.
