# =====================================================================
# Create service - Rust (tonic gRPC)
# Build context: PROJECT ROOT (so the shared proto/ folder is reachable)
# Assumes: Cargo package name "create-service", build.rs compiles
#          ../proto/reservation.proto with tonic-build
# =====================================================================

# ---- Stage 1: build ----
FROM rust:1-slim-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends \
        protobuf-compiler pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY proto/ ./proto/
COPY create-service/ ./create-service/

WORKDIR /app/create-service
RUN cargo build --release

# ---- Stage 2: small runtime image ----
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home appuser

# If your Cargo package has a different name, change both "create-service" below
COPY --from=build /app/create-service/target/release/create-service /usr/local/bin/create-service

USER appuser
EXPOSE 50051

# IMPORTANT: the server must listen on 0.0.0.0:50051, not 127.0.0.1,
# or the other containers cannot reach it.
CMD ["create-service"]
