FROM rust:1.100-slim-trixie AS chef
RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential pkg-config \
    && rm -rf /var/lib/apt/lists/*
RUN cargo install cargo-chef --locked
ENV CARGO_PROFILE_RELEASE_STRIP=true
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --locked -p shortener-server --recipe-path recipe.json
COPY . .
RUN cargo build --release --locked -p shortener-server

FROM debian:trixie-slim
RUN useradd --system --create-home app && mkdir /data && chown app /data
COPY --from=builder /app/target/release/shortener /usr/local/bin/shortener
USER app
ENV BIND_ADDR=0.0.0.0:3000 DATABASE_URL=sqlite:///data/shortener.db?mode=rwc
VOLUME /data
EXPOSE 3000
CMD ["shortener"]
