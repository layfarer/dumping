# shortener

A full-stack URL shortener in **Rust (edition 2024)**, built as a learning project: every layer of a
real web service is present, small enough to read in an afternoon, and covered by tests.

- **Web:** Axum 0.8 + Tokio, server-rendered HTML with Askama templates and **htmx**
- **Data:** SQLite through **SeaORM 2.0** (entities, migrations, repositories)
- **Auth:** Argon2id passwords + opaque, server-side **session cookies**
- **Protection:** per-IP **rate limiting** (governor), strict CSP, CSRF origin check
- **Speed:** **moka** in-memory cache on the redirect path, **async click tracking** through a Tokio channel

59 automated tests: unit (domain), integration (real SQLite), and end-to-end (real router).

---

## Quick start

```bash
cp .env.example .env          # optional, everything has defaults
cargo run -p shortener-server # http://localhost:3000
cargo test --workspace
```

Requires Rust **1.94+** (edition 2024). SQLite is bundled. Nothing else to install.
The database file is created in `./data/` and migrations run automatically on start-up.

Or with Docker:

```bash
docker build -t shortener . && docker run -p 3000:3000 -v shortener-data:/data shortener
```

### Try it

1. Open <http://localhost:3000>, sign up, and create a link on the dashboard.
2. Or use the JSON API with the session cookie:

```bash
curl -c jar -d 'email=me@example.com&password=correct-horse-battery' localhost:3000/register
curl -b jar -H 'Content-Type: application/json' \
     -d '{"url":"https://tokio.rs","alias":"tokio","ttl_days":30}' localhost:3000/api/v1/links
curl -i localhost:3000/tokio        # 307 -> https://tokio.rs/
curl -b jar localhost:3000/api/v1/links
```

---

## Architecture

A Cargo workspace with one crate per layer. Dependencies point **inwards**: the domain knows nothing
about HTTP or SQL.

```
                      ┌───────────────────────────────────────────┐
  HTTP  ───────────►  │ shortener-server   (networking / web)     │
                      │ routes · controllers · middleware · views │
                      └──────────────┬────────────────────────────┘
                                     │ calls services
                      ┌──────────────▼────────────────────────────┐
                      │ shortener-core     (domain)               │
                      │ models · services · repository TRAITS     │
                      └──────────────▲────────────────────────────┘
                                     │ implements traits
                      ┌──────────────┴────────────────────────────┐
                      │ shortener-dal      (data access layer)    │
                      │ SeaORM repositories · mapping             │
                      └───────┬───────────────────────┬───────────┘
                              │                       │
                      ┌───────▼──────┐        ┌───────▼──────┐
                      │ entity       │        │ migration    │
                      │ (DB tables)  │        │ (schema)     │
                      └──────────────┘        └──────────────┘
```

| Crate              | Concept                                                              | What lives there                                                                                                                 |
| ------------------ | -------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `entity`           | **Entity**                                                           | SeaORM table definitions (`users`, `links`, `link_clicks`, `sessions`) and their relations.                                      |
| `migration`        | **Migration**                                                        | Versioned schema changes (`sea-orm-migration`), also a standalone CLI.                                                           |
| `shortener-core`   | **Model, core, services**                                            | Domain models, validation, password hashing, short-code generation, `AuthService`, `LinkService`, and the **repository traits**. |
| `shortener-dal`    | **DAL, repository layer**                                            | SeaORM implementations of the traits, SQLite pool setup (WAL, foreign keys), entity ⇄ model mapping, error translation.          |
| `shortener-server` | **Networking, routes, controllers, htmx, auth, rate limiter, cache** | Axum router, controllers, extractors, middleware, templates, the click worker.                                                   |

### Entity vs. model

- An **entity** (`entity::link::Model`) is one database row, shaped by the table.
- A **domain model** (`shortener_core::model::Link`) is what the business logic works with.
- A **view model** (`shortener_server::views::LinkRow`) holds pre-formatted strings for a template.

The DAL converts entity → model in `mapping.rs`, so SeaORM types never leak upwards. Example: the
password hash lives in the entity, but the domain `User` has no such field; only `UserCredentials`
(visible to `AuthService` alone) carries it, so it cannot end up in a template by accident.

### Repository pattern

`shortener-core::repository` declares traits (`UserRepository`, `LinkRepository`, `SessionRepository`,
`ClickRepository`, `HealthProbe`). Services hold `Arc<dyn …>`, which gives two benefits:

- Services are unit-tested with in-memory fakes (`service/fakes.rs`), with no database at all.
- The DAL can be tested on its own against a real SQLite file (`shortener-dal/tests`).

### Request flow

```
request
 → middleware: request-id → trace → timeout → CSRF origin check → general rate limit → CSP headers
 → router (route table in routes.rs)
 → extractor: CurrentUser (session cookie → AuthService)
 → controller (parse form/JSON → call a service)
 → service (validate → repository)
 → repository (SeaORM → SQLite)
 → Askama template / JSON → response
```

---

## Features and where to find them

### Routes

| Method & path                                           | Auth    | Purpose                                         |
| ------------------------------------------------------- | ------- | ----------------------------------------------- |
| `GET /`                                                 | –       | Landing page                                    |
| `GET/POST /register`, `GET/POST /login`, `POST /logout` | –       | Account pages                                   |
| `GET /dashboard`                                        | session | Dashboard (first page of links)                 |
| `POST /links`                                           | session | **htmx**: create a link, returns the new `<tr>` |
| `GET /links?q=&page=`                                   | session | **htmx**: search and infinite scroll fragments  |
| `DELETE /links/{id}`                                    | session | **htmx**: delete a link                         |
| `GET/POST /api/v1/links`                                | session | JSON API                                        |
| `GET /healthz`                                          | –       | Liveness + DB ping                              |
| `GET /static/{file}`                                    | –       | Embedded assets (htmx, CSS, JS)                 |
| `GET /{code}`                                           | –       | **The redirect** (307)                          |

Static routes always win over `/{code}`; custom aliases are checked against a reserved list
(`login`, `api`, `static`, …) so they can never shadow a route.

### htmx

Pages are plain server-rendered HTML; htmx adds interactivity without writing a SPA:

- **Create:** `hx-post="/links"` with `hx-swap="afterbegin"` prepends the returned row.
- **Validation errors:** the server answers `422` with `HX-Retarget: #create-error` and an HTML
  fragment. htmx ignores 4xx by default, so `static/app.js` opts in to swapping `422`.
- **Live search:** `hx-trigger="input changed delay:300ms"` on the search box.
- **Infinite scroll:** a sentinel `<tr hx-trigger="revealed">` fetches the next page.
- **Delete:** `hx-delete` with `hx-swap="outerHTML"` and an empty response removes the row.
- **Expired sessions:** htmx requests without a session get `401` + `HX-Redirect: /login`.

htmx is vendored (`static/htmx.min.js`, v2.0.4, 0BSD) and embedded in the binary, so the strict
Content-Security-Policy (`script-src 'self'`) needs no exceptions and no inline scripts exist.

### Authentication

- Passwords are hashed with **Argon2id** on Tokio's blocking pool (`spawn_blocking`), so hashing never
  stalls the async executor.
- Login returns a random 256-bit **token** in an `HttpOnly; SameSite=Lax` cookie (`Secure` over HTTPS).
  The database stores only the **SHA-256 of the token**, so a leaked database cannot be replayed as cookies.
- Unknown e-mail and wrong password take the same time (a dummy hash is verified) and return the same message.
- `CurrentUser` / `MaybeUser` are Axum extractors. Unauthenticated requests are rejected differently per
  client: `/api/*` → JSON 401, htmx → `HX-Redirect`, browsers → 303 to `/login`.
- Expired sessions are purged by a background maintenance task.

### Rate limiter (`middleware/rate_limit.rs`)

Built on `governor` (GCRA, keyed by client IP). Three limiters:

| Limiter   | Applies to                         | Default            |
| --------- | ---------------------------------- | ------------------ |
| `general` | every request, including redirects | 20 req/s, burst 60 |
| `auth`    | `POST /login`, `POST /register`    | 10 / minute        |
| `write`   | creating / deleting links          | 60 / minute        |

Exceeded → `429` with a `Retry-After` header. IPv6 clients are bucketed by `/64`.
`X-Forwarded-For` is honoured **only** when `TRUST_PROXY=true`; otherwise it could be spoofed to dodge limits.
A maintenance task calls `retain_recent()` so the per-IP state cannot grow forever.

### Cache (`cache.rs`)

`GET /{code}` is the hot path, so lookups go through a **moka** cache:

- **Miss coalescing:** `try_get_with` runs a single DB query even if many requests miss the same code at once.
- **Negative caching:** unknown codes are cached for 15 s (configurable) so scanners cannot hammer SQLite.
- **Per-entry TTL** (`moka::Expiry`): hits live 5 min but never beyond the link's own `expires_at`.
- **Explicit invalidation** on create and delete. Without it, a code that was just 404 would stay 404, and
  a deleted link would keep redirecting. Both cases have tests.

### Click tracking (`clicks.rs`)

Redirects never write to the database. The handler `try_send`s a `ClickEvent` into a bounded
`tokio::sync::mpsc` channel (dropping it if the queue is full), and a background `ClickWorker` writes batches
in one transaction (flush on batch size or every 2 s, using `tokio::select!` over `recv_many` and an interval).
On shutdown the channel closes and the worker flushes what is left. The DAL skips clicks of links deleted in the
meantime, so one stale event cannot fail a whole batch.

### Networking (`main.rs`, `routes.rs`)

Tokio `TcpListener`, `into_make_service_with_connect_info` (client address for the rate limiter), graceful
shutdown on Ctrl+C / SIGTERM, per-request timeout, 16 KiB body limit, gzip compression, request IDs
(`x-request-id`, echoed back and attached to every log line), plus security headers and a CSRF origin guard.

### Database notes (SQLite)

`Database::connect` sets `journal_mode=WAL`, `synchronous=NORMAL`, `foreign_keys=ON` (off by default in
SQLite!) and a 5 s `busy_timeout`. Unique-constraint violations are translated into a domain `Conflict` error,
which is how "alias already taken" works without a racy check-then-insert.

---

## Configuration

All settings come from environment variables (a `.env` file is loaded if present). See
[`.env.example`](.env.example) for the full list with defaults.

## Testing

```bash
cargo test --workspace
```

| Suite                           | Count | What it covers                                                                                                                                                          |
| ------------------------------- | ----- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `shortener-core` unit tests     | 28    | validation, code generation, tokens, Argon2, auth and link services (with fakes)                                                                                        |
| `shortener-dal/tests`           | 8     | every repository against real SQLite + real migrations: constraints, FK enforcement, pagination, ownership, click batches                                               |
| `shortener-server/tests/web.rs` | 23    | full HTTP flows: register/login/logout, cookie flags, htmx fragments, redirects, click counting, cache invalidation, JSON API, rate limits, CSRF, escaping, body limits |

End-to-end tests send requests in-process with `tower::ServiceExt::oneshot` against a temporary SQLite file.

## Migrations

They run automatically at start-up. To manage them manually:

```bash
DATABASE_URL=sqlite://data/shortener.db?mode=rwc cargo run -p migration -- status
cargo run -p migration -- down      # roll back the last one
```

To add one, create `crates/migration/src/mYYYYMMDD_NNNNNN_name.rs` and register it in `lib.rs`.

## Project layout

```
crates/
  entity/            SeaORM entities
  migration/         schema migrations (+ CLI)
  shortener-core/    domain: models, services, repository traits, validation
  shortener-dal/     SeaORM repositories (+ integration tests)
  shortener-server/  Axum app
    src/controllers/   account, pages, links (htmx), redirect, api, health, assets
    src/middleware/    rate_limit, security (CSP + CSRF)
    templates/         Askama templates (+ partials/ for htmx fragments)
    static/            htmx.min.js, app.js, style.css
    tests/web.rs       end-to-end tests
```

## Design decisions and limitations

- **Session cookies, not JWT:** sessions are revocable (logout really logs out), and the cookie holds no data.
- **307 redirects, not 301:** a permanent redirect would be cached by browsers, so deleted or expired links would
  keep working and clicks would go uncounted.
- **SQLite** allows one writer at a time. That is fine for this workload (reads dominate, writes are batched),
  but it also means the app is meant to run as **a single instance**. The cache and rate limiters are in-process,
  so running several instances would need a shared store (e.g. Redis) and a different database.
- **Registration reveals whether an e-mail is taken.** Common trade-off; the alternative is an e-mail verification flow.
- No e-mail verification, password reset, or per-link analytics UI yet. The `link_clicks` table already stores the data.
- The dev profile optimises `argon2` (see root `Cargo.toml`); at `opt-level = 0` one hash takes seconds.

## Ideas to extend

QR codes, click analytics charts from `link_clicks`, API keys for scripts, link editing, an admin role,
Prometheus metrics, OpenAPI docs, password reset by e-mail.
