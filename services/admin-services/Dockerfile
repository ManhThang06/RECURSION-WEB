# Stage 1: Build release binary from workspace
FROM rust:1-slim-bookworm AS builder

WORKDIR /app

COPY . .
RUN cargo build --release --bin admin-services

# Stage 2: Minimal runtime image
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -m -u 10001 appuser \
    && mkdir -p /uploads \
    && chown -R appuser:appuser /uploads

COPY --from=builder /app/target/release/admin-services /usr/local/bin/admin-services

USER appuser

ENV HOST=0.0.0.0 \
    PORT=8002 \
    UPLOAD_DIR=/uploads \
    RUST_LOG=admin_services=info,admin_shared=info,tower_http=info

EXPOSE 8002

HEALTHCHECK --interval=15s --timeout=5s --start-period=20s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8002/api/v1/admin/health || exit 1

CMD ["admin-services"]
