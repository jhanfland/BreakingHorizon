FROM rust:1.82-slim AS builder
WORKDIR /app
# Copy manifest first for a cacheable dependency layer
COPY Cargo.toml ./
# Stub main so cargo can fetch and compile deps before we copy real source
RUN mkdir src && echo "fn main() {}" > src/main.rs
# Download & compile deps (this layer is cached unless Cargo.toml changes)
RUN cargo build --release
# Now replace stub with real source
RUN rm -rf src
COPY src ./src
# Touch main.rs so cargo knows to re-link the final binary
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/ingestion /usr/local/bin/ingestion
CMD ["ingestion"]
