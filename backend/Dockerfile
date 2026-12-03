FROM rust:bookworm AS builder

WORKDIR /app

# Cache dependencies first
COPY Cargo.toml Cargo.lock* ./
RUN mkdir -p src && echo "fn main() {}" > src/main.rs
RUN cargo build --release && rm -rf src

# Build application (migrations are embedded via sqlx::migrate!)
COPY migrations ./migrations
COPY src ./src
RUN rm -rf target/release/.fingerprint/brainsprout-backend-* target/release/brainsprout-backend target/release/deps/brainsprout_backend* && touch src/lib.rs src/main.rs && cargo build --release --bin brainsprout-backend

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/brainsprout-backend /app/brainsprout-backend
RUN mkdir -p /app/storage/images /app/storage/media /app/storage/models

EXPOSE 8080
CMD ["/app/brainsprout-backend"]
