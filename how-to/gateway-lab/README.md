# gateway-lab 🧪

A small Rust (axum) project for learning the big picture of **Redis · rate limiting · load balancing · nginx · Caddy**.

## Big picture

```
            client
              │
     ┌────────┴─────────┐
     ▼                  ▼
  nginx :8080       caddy :8081      ← reverse proxy + load balancer (same job, pick either)
     └────────┬─────────┘
   round-robin│
      ┌───────┼───────┐
      ▼       ▼       ▼
    app1    app2    app3             ← 3 identical, stateless copies of the Rust app
      └───────┼───────┘
              ▼
            Redis                    ← the only place that holds shared state
```

## Core concepts

**1. Reverse proxy**
Clients talk only to nginx/Caddy and never know where the app runs. The proxy handles load balancing, TLS, headers, health checks and request limiting.

**2. Load balancing**
Several identical instances. The proxy spreads requests across them.
Common algorithms: *round-robin* (take turns), *least_conn* (least busy instance), *ip_hash* (same client → same instance).
Health checks: *passive* (nginx OSS: eject a backend after failures) vs *active* (Caddy: probes `/health` on a timer).

**3. Stateless app**
To scale horizontally, the app keeps no shared state in memory. Counters, cache, sessions and rate-limit data live in Redis. Try `/hits`: all 3 instances increment the same number.

**4. What Redis is used for here**

| Endpoint   | Pattern                                  | Key commands            |
|------------|------------------------------------------|-------------------------|
| `/hits`    | shared counter                           | `INCR`                  |
| `/slow`    | cache-aside (miss → compute → store, TTL)| `GET` / `SETEX`         |
| `/limited` | rate limiter                             | `INCR` + `EXPIRE` (Lua) |

If Redis is down, `/hits` returns `503` instead of a fake number. `/limited` fails open (see below).

**5. Rate limiter**
Limit each client to N requests per time window.
- Implementation: *fixed window*. Key `rl:<ip>`, `INCR`, set `EXPIRE 10s` on the first hit, return `429` after 5.
- Counting in **Redis** keeps the limit correct no matter which instance handles the request (in-memory counters would give each client 3× the quota).
- A Lua script makes `INCR` + `EXPIRE` atomic. The script object is built once at startup and shared by all requests.
- Alternatives: *sliding window* (smoother, costlier), *token bucket* (allows bursts).

**6. Client IP and `X-Forwarded-For`**
The limiter keys on the client IP, which the app reads from `X-Forwarded-For`.
- The proxy must **overwrite** the header, not append to it. nginx uses `proxy_set_header X-Forwarded-For $remote_addr`. Caddy overwrites it by default.
- The app trusts only the **last** entry, the one written by our own proxy. Anything before it is client-controlled.
- If the app trusted the first entry, a client could send a fake `X-Forwarded-For` on every request, get a fresh quota each time, and bloat Redis with junk keys.
- This works for exactly one proxy hop. With a CDN or several proxy layers, you must count the hops you trust.

**7. Two layers of rate limiting**
- **Edge (nginx `limit_req`)**: cheap, rejects early, but only knows IP/URL and its state lives inside nginx.
- **App + Redis**: flexible (per user, API key, plan) and shared across instances.
- In practice, use both.

**8. nginx vs Caddy**

|                       | nginx                          | Caddy                          |
|-----------------------|--------------------------------|--------------------------------|
| Config                | detailed, many directives      | short (Caddyfile)              |
| HTTPS                 | manual certs (e.g. certbot)    | **automatic** Let's Encrypt    |
| Active health checks  | Plus (paid) only               | built in                       |
| Ecosystem             | huge, battle-tested            | smaller, easy to use           |

**9. Running it reliably in containers**
- **Startup order**: `depends_on` with `condition: service_healthy` waits until Redis answers `PING`. Plain `depends_on` only waits for the container to start, so the app could panic on its first Redis connection.
- **Restart policy**: `restart: on-failure` brings an app back if it still crashes at boot.
- **Graceful shutdown**: the app is PID 1 in its container and Linux gives PID 1 no default signal action. The app handles `SIGTERM` explicitly, so `docker compose down` finishes quickly instead of waiting 10s for `SIGKILL`.
- **Image build**: dependencies are compiled in a cached layer, `Cargo.lock` pins versions, and the final image runs as a non-root user.

## Run

Prerequisites:
- Docker Desktop (or Docker Engine) with Compose v2
- Rust toolchain, only to generate `Cargo.lock` once
- `curl`

```bash
cargo generate-lockfile
docker compose up --build
```

Endpoints are available through nginx (`:8080`) and Caddy (`:8081`).

Check that all 6 services are up (redis should show `healthy`):

```bash
docker compose ps
```

## Experiments

```bash
# 1. Load balancing: served_by cycles app1 → app2 → app3
for i in 1 2 3 4 5 6; do curl -s localhost:8080/; done
for i in 1 2 3 4 5 6; do curl -s localhost:8081/; done      # Caddy

# 2. Shared state: total_hits keeps increasing across instances
for i in 1 2 3 4; do curl -s localhost:8080/hits; done

# 3. Cache: first call MISS (~2s), then HIT (instant) for 10s
time curl -s localhost:8080/slow; time curl -s localhost:8080/slow

# 4. Redis rate limit: first 5 → 200, then 429, regardless of instance
for i in $(seq 1 8); do curl -s -o /dev/null -w "%{http_code}\n" localhost:8080/limited; done

# 5. Edge rate limit (nginx): ~1 req/s + burst of 3
for i in $(seq 1 8); do curl -s -o /dev/null -w "%{http_code}\n" localhost:8080/edge-limited; done

# 6. Spoofed X-Forwarded-For must NOT bypass the limiter (still 5x 200, then 429)
#    Wait 10s after experiment 4 so the old key expires
for i in $(seq 1 8); do curl -s -o /dev/null -w "%{http_code}\n" -H "X-Forwarded-For: 9.9.9.$i" localhost:8080/limited; done

# 7. Failover: stop one instance, traffic keeps flowing
docker compose stop app2
sleep 6   # Caddy probes /health every 5s, give it time to eject app2
for i in 1 2 3 4 5 6; do curl -s localhost:8081/; done

# 8. Inspect Redis
docker compose exec redis redis-cli keys '*'
docker compose exec redis redis-cli --scan --pattern 'rl:*'   # find the real key
docker compose exec redis redis-cli ttl "rl:172.18.0.1"       # use the real key
```

Expected results:
- Experiment 4: `200` five times, then `429`. The `200` responses carry `x-ratelimit-remaining` and the `429` responses carry `retry-after`.
- Experiment 5: about 4 responses `200` (1 normal + burst of 3), then `429`. The app never sees the rejected requests.
- Experiment 6: same as experiment 4. If you see `200` eight times, the app is trusting a client-controlled header.
- Experiment 7: only app1 and app3 answer. Through nginx (`:8080`) the first 1-2 requests may fail before the passive check ejects app2. Bring it back with `docker compose start app2`.
- On Docker Desktop (macOS) the IP in `rl:<ip>` is usually the VM gateway, so every request from your machine shares one key.

## Try next
- Switch to `least_conn` / `ip_hash` (nginx) or `lb_policy` (Caddy) and watch the distribution change. Then run `docker compose restart nginx caddy`.
- Change `limit` / `window_secs` in `src/main.rs`, then `docker compose up --build -d`.
- Reimplement the limiter as *token bucket* or *sliding window* (Redis sorted set).
- Stop Redis (`docker compose stop redis`): the limiter currently **fails open** and `/hits` returns `503`. What changes if the limiter fails closed?
- `/slow` has a cache stampede: concurrent misses all sleep 2s and all write the cache. Add a `SET NX` lock to prevent it.

## Stop and clean up

```bash
docker compose down                  # stop + remove containers and network
docker compose down --rmi local      # also remove the locally built gateway-lab image
docker compose down -v --rmi all     # everything, including volumes and pulled images
```

An image can only be removed when no container uses it, and `compose down` removes the containers first, so `--rmi` works.

## Troubleshooting

| Symptom | Likely cause |
|---|---|
| `cannot connect redis`, then the app exits | Redis was not ready. Check the Redis `healthcheck` and `restart: on-failure` |
| nginx: `host not found in upstream` | An app container exited. Run `docker compose logs app1` |
| `Cargo.lock not found` during build | `cargo generate-lockfile` was not run, or `.dockerignore` excludes it |
| Port 8080/8081 already in use | Change the mapping in `compose.yaml`, for example `"9080:80"` |
| `429` on the very first request | An old `rl:*` key has not expired. Wait 10s or run `redis-cli flushall` |

## Layout
```
src/main.rs           app + Redis + rate limiter + graceful shutdown (commented)
nginx/nginx.conf      upstream, proxy headers, limit_req
caddy/Caddyfile       reverse_proxy, lb_policy, health check
compose.yaml          redis + 3 app instances + nginx + caddy
Dockerfile            multi-stage build, cached dependency layer, non-root runtime
Cargo.lock            pinned dependency versions (generate once, commit it)
.dockerignore         keeps target/ and .git out of the build context
```
