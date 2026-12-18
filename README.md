# Block Tarpit

A bounded, isolated SSH honeypot for an original terminal falling-block puzzle.
A decoy banner presents the puzzle as an interactive shell-access challenge.
No performance, password, session argument, or command can grant shell access.

## Run locally

```sh
cargo test
cargo run --release
```

The board renders every 850 ms. Keys: A/D move, W rotates, S drops one step,
X drops a piece, Q exits. In a line-buffered terminal, press Enter after commands.
The game ends on overflow, disconnect, explicit exit or a 180-second deadline. An external timeout also terminates blocked sessions.

## Isolated container

```sh
docker compose up -d --build
ssh -p 2222 visitor@127.0.0.1
docker compose logs -f
docker compose down
```

The demonstration account is intentionally empty-password, and only exists inside
the decoy container. The server accepts only this account and invokes only the
game; the account’s shell is a fixed wrapper that starts only the game. No forwarding, host mounts, real
credentials, or privileged container access is needed.

**The default binding is localhost only.** Do not use the decoy as real SSH
authentication. Test in a dedicated lab before routing traffic from a network
you administer. Never deploy this on the existing legitimate SSH port. Keep real
SSH keys and services separate. A remote client can disconnect whenever it wants.
The container is bounded, not a mechanism to force someone to stay connected.

The host key is temporary and changes on container recreation. The server logs
connection events to Docker; the game prints a session summary to the client.
Passwords are not recorded.

## Validation

CI builds the Rust engine, runs its unit tests, and starts the isolated SSH
container. It then asserts that a remote command only enters the puzzle and
does not execute a shell. This first revision is a prototype and should not be
considered a hardened production honeypot.
