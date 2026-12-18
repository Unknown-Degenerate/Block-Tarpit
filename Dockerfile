FROM rust:1.85-bookworm AS builder
WORKDIR /src
COPY Cargo.toml ./
COPY src ./src
RUN cargo test && cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends openssh-server passwd \
 && rm -rf /var/lib/apt/lists/*
COPY --from=builder /src/target/release/block-tarpit /usr/local/bin/block-tarpit
COPY sshd_config /etc/ssh/sshd_config
COPY entrypoint.sh /usr/local/bin/entrypoint
COPY session.sh /usr/local/bin/tarpit-session
RUN chmod 0755 /usr/local/bin/entrypoint /usr/local/bin/block-tarpit /usr/local/bin/tarpit-session \
 && useradd --no-create-home --home-dir /nonexistent --shell /usr/local/bin/tarpit-session visitor \
 && passwd -d visitor \
 && rm -f /etc/ssh/ssh_host_*_key /etc/ssh/ssh_host_*_key.pub
EXPOSE 2222
ENTRYPOINT ["/usr/local/bin/entrypoint"]
