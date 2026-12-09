# Stage 1: Build release binary from workspace
FROM rust:1-slim-bookworm AS builder

WORKDIR /app

COPY . .
RUN cargo build --release --bin user-services

# Stage 2: Minimal runtime image
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -m -u 10001 appuser

COPY --from=builder /app/target/release/user-services /usr/local/bin/user-services

USER appuser

ENV HOST=0.0.0.0 \
    PORT=8001 \
    RUST_LOG=user_services=info,user_shared=info,tower_http=info

EXPOSE 8001

HEALTHCHECK --interval=15s --timeout=5s --start-period=20s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8001/api/v1/health || exit 1

CMD ["user-services"]
