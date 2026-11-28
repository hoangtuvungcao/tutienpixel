# syntax=docker/dockerfile:1.7

FROM rust:1.93-bookworm AS builder
WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
COPY data/game_data.json data/world_data.json ./data/

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    cargo build --locked --release --bin tutienpixel-server && \
    install -D /src/target/release/tutienpixel-server /out/tutienpixel-server

FROM debian:bookworm-slim AS runtime

ENV APP_ENV=production \
    BIND_ADDR=0.0.0.0 \
    PORT=3001 \
    GAME_BASE_DIR=/app \
    RUST_LOG=info

RUN apt-get update \
    && apt-get install --no-install-recommends -y ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 game \
    && useradd --system --uid 10001 --gid game --home-dir /nonexistent --shell /usr/sbin/nologin game \
    && install -d -o 10001 -g 10001 /app/data /app/web /app/migrations /opt/tutienpixel-seed-data

COPY --from=builder --chown=10001:10001 /out/tutienpixel-server /usr/local/bin/tutienpixel-server
COPY --from=builder --chown=10001:10001 /src/migrations/ /app/migrations/
COPY --chown=10001:10001 web/ /app/web/
COPY --chown=10001:10001 data/game_data.json data/world_data.json data/server_config.json data/giftcodes.json /opt/tutienpixel-seed-data/
COPY --chown=10001:10001 deploy/entrypoint.sh /usr/local/bin/tutienpixel-entrypoint

RUN chmod 0555 /usr/local/bin/tutienpixel-server /usr/local/bin/tutienpixel-entrypoint \
    && chmod -R a=rX /app/web /app/migrations /opt/tutienpixel-seed-data \
    && chown -R 10001:10001 /app/data

WORKDIR /app
USER 10001:10001

EXPOSE 3001
VOLUME ["/app/data"]

HEALTHCHECK --interval=30s --timeout=5s --start-period=60s --retries=3 \
    CMD curl --fail --silent --show-error http://127.0.0.1:3001/ready >/dev/null || exit 1

ENTRYPOINT ["/usr/local/bin/tutienpixel-entrypoint"]
