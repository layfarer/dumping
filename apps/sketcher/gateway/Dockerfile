FROM lukemathwalker/cargo-chef:latest-rust-1-slim-bookworm AS chef
WORKDIR /app/gateway

FROM chef AS planner
COPY gateway .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS build
RUN apt-get update && apt-get install -y --no-install-recommends protobuf-compiler
# Build the dependencies first so that Docker can cache this layer.
COPY --from=planner /app/gateway/recipe.json .
RUN cargo chef cook --release --recipe-path recipe.json
COPY proto /app/proto
COPY gateway .
RUN cargo build --release

# Keep the runtime image small.
FROM debian:bookworm-slim
# The first process in a container ignores SIGINT and SIGTERM unless it installs handlers.
# tini runs as PID 1 and forwards the signals, so Ctrl+C and docker stop work.
RUN apt-get update && apt-get install -y --no-install-recommends tini \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/gateway/target/release/gateway /usr/local/bin/gateway
ENTRYPOINT ["tini", "--"]
CMD ["gateway"]
