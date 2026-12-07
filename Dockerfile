# syntax=docker/dockerfile:1
# Multi-stage: build Rust -> image runtime kecil (debian slim + binary).
# Base image memakai Rust stabil terbaru: Cargo.lock butuh rustc >= 1.89
# (uuid 1.29.x, icu_* 2.4.x). Jangan pin ke 1.85.
FROM rust:bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY web ./web
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/nusantara-webhook-chat /usr/local/bin/nusantara-webhook-chat
# Prompt default ikut di image; di VPS di-override lewat volume mount
# (lihat scripts/deploy.sh) supaya bisa diedit tanpa rebuild.
COPY system-prompt.md ./system-prompt.md
RUN mkdir -p /app/data && chown -R nobody:nogroup /app/data
USER nobody
ENV HOST=0.0.0.0 PORT=8080 DATA_DIR=/app/data
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD curl -fsS http://127.0.0.1:8080/health || exit 1
CMD ["nusantara-webhook-chat"]
