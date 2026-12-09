FROM rust:1.100-slim-bookworm AS chef
RUN cargo install cargo-chef --locked
ENV CARGO_PROFILE_RELEASE_STRIP=true
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 appuser
COPY --from=builder /app/target/release/hello-tofu /usr/local/bin/hello-tofu
USER appuser
EXPOSE 8080
CMD ["hello-tofu"]
