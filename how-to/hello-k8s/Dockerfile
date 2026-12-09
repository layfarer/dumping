# ----- Stage 1: base image with cargo-chef installed
FROM rust:1.100-slim-bookworm AS chef
RUN cargo install cargo-chef --locked
WORKDIR /app

# ----- Stage 2: compute a "recipe" (the dependency list only, no source code)
FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ----- Stage 3: build
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release

# Stage 4: minimal runtime (same Debian release as the builder for glibc compatibility)
FROM debian:bookworm-slim
WORKDIR /app
RUN useradd --system --uid 10001 appuser
COPY --from=builder /app/target/release/hello-k8s /usr/local/bin/hello-k8s
USER appuser
EXPOSE 8080
CMD ["hello-k8s"]
