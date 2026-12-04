FROM rust:1.100-slim AS build
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends build-essential \
    pkg-config && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --release -p shortener-server

FROM debian:stable-slim
RUN useradd --system --create-home app && mkdir /data && chown app /data
COPY --from=build /app/target/release/shortener /usr/local/bin/shortener
USER app
ENV BIND_ADDR=0.0.0.0:3000 DATABASE_URL=sqlite:///data/shortener.db?mode=rwc
VOLUME /data
EXPOSE 3000
CMD [ "shortener" ]
