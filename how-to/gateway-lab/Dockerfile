FROM rust:1.100-bookworm AS build
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
COPY src ./src
RUN touch src/main.rs && cargo build --release --locked

COPY src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 app
COPY --from=build /app/target/release/gateway-lab /usr/local/bin/gateway-lab
USER app
EXPOSE 3000
CMD ["gateway-lab"]
