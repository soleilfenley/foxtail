FROM rust:1-slim AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo clean -p foxtail && cargo build --release

FROM debian:trixie-slim
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
        && rm -rf /var/lib/apt/lists/*
COPY --from=builder /build/target/release/foxtail /app/foxtail

RUN useradd -m bot \
        && mkdir -p /data \
        && chown bot:bot /data
USER bot
CMD [ "./foxtail" ]