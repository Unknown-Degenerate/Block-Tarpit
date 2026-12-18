FROM rust:1.85-bookworm AS builder
WORKDIR /src
COPY Cargo.toml ./
COPY match_schema.sql rotation.conf ./
COPY src ./src
RUN cargo test && cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends openssh-server passwd sqlite3 \
 && rm -rf /var/lib/apt/lists/*
COPY --from=builder /src/target/release/fail2play /usr/local/bin/fail2play
COPY sshd_config /etc/ssh/sshd_config
COPY schema.sql /usr/local/share/fail2play/schema.sql
COPY match_schema.sql /usr/local/share/fail2play/match_schema.sql
COPY entrypoint.sh /usr/local/bin/entrypoint
COPY session.sh /usr/local/bin/fail2play-session
RUN chmod 0755 /usr/local/bin/entrypoint /usr/local/bin/fail2play /usr/local/bin/fail2play-session \
 && useradd --no-create-home --home-dir /nonexistent --shell /usr/local/bin/fail2play-session visitor \
 && passwd -d visitor \
 && rm -f /etc/ssh/ssh_host_*_key /etc/ssh/ssh_host_*_key.pub
EXPOSE 2222
ENTRYPOINT ["/usr/local/bin/entrypoint"]
