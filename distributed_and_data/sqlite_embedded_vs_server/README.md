# sqlite-embedded-vs-server 🗃️

A small Rust project for understanding **where a SQLite-style database can live** and what that changes:

1. **Embedded** — the engine is a library inside your binary.
2. **Server** — the engine sits in its own process behind a network API.
3. **Turso** — a SQLite-compatible engine rewritten in Rust (still embedded), with async I/O and concurrent writes.

## Big picture

```
MODE 1 — EMBEDDED                     MODE 2 — SERVER (self-made)                MODE 3 — TURSO (embedded, Rust engine)

┌─────────────────────┐              ┌────────────┐  HTTP  ┌──────────────────┐   ┌─────────────────────┐
│ your app (1 binary) │              │ client app │ ─────► │ server process   │   │ your app (1 binary) │
│ ┌─────────────────┐ │              │ (no DB)    │ ◄───── │ ┌──────────────┐ │   │ ┌─────────────────┐ │
│ │ SQLite (C lib)  │ │              └────────────┘        │ │ SQLite (lib) │ │   │ │ Turso (Rust lib)│ │
│ └───────┬─────────┘ │              ┌────────────┐        │ └──────┬───────┘ │   │ │ async + MVCC    │ │
└─────────┼───────────┘              │ client app │ ─────► └────────┼─────────┘   │ └───────┬─────────┘ │
          ▼                          └────────────┘                 ▼             └─────────┼───────────┘
      embedded.db                                               server.db                   ▼
   function call, same process                          network call, other process     turso.db
                                                                                    function call, same process
```

## Core concepts

**1. SQLite is a library, not a server.**
Postgres/MySQL run as a separate process you connect to. SQLite is linked into your app; the "database" is a file, and each SQL statement is a **function call**. No port, no auth, no connection pool, no network. In Rust: `rusqlite` with the `bundled` feature compiles SQLite's C source into your binary.

**2. "SQLite as a backend" means wrapping it.**
SQLite has no server mode of its own. To run it as a separate backend you put *one process in charge of the file* and expose a network protocol. `server.rs` is exactly that: inside, it is still `EmbeddedStore`, plus an HTTP layer. Real products follow the same idea: **libSQL/sqld**, **rqlite**, **LiteFS**.

**3. Turso = same idea as SQLite, different engine.**
Turso Database (formerly *Limbo*) is a from-scratch rewrite of SQLite in Rust. It keeps SQL and file-format compatibility, but changes things SQLite's design makes hard:
- **Native async API** (here wrapped in a private runtime so it fits the sync trait).
- **MVCC + `BEGIN CONCURRENT`**: multiple writers in parallel instead of one global write lock.
- Built-in simulation testing, WASM target, encryption, vector search, sync.

**4. The trait is the deployment boundary.**
`NoteStore` has three implementations: `EmbeddedStore` (rusqlite), `RemoteStore` (HTTP), `TursoStore` (Turso). The demo code never changes, only the cost model does.

**5. Trade-offs**

| | SQLite embedded | SQLite behind a server | Turso embedded |
|---|---|---|---|
| Per-query latency | µs (function call) | 100s of µs–ms (network) | µs (function call) |
| Operations | ~zero: 1 binary + 1 file | extra service to run | ~zero: 1 binary + 1 file |
| Multiple machines | no (same host only) | yes | no (same host only) |
| Concurrent writers | 1 at a time (WAL: readers + 1 writer) | still 1 (server just queues them) | **many** (MVCC, conflict → retry) |
| Failure modes | no network errors | network/server down | no network errors; write conflicts at COMMIT |
| Maturity | decades | depends on wrapper | young (0.x) |

**6. What a server does *not* fix.**
Putting SQLite behind a network doesn't lift the single-writer limit; it only serializes writes in one place. Removing that limit needs a different engine (Turso MVCC) or a different database (Postgres).

**7. MVCC in one paragraph.**
Normal SQLite: a writer takes the write lock at the start; other writers wait. With `BEGIN CONCURRENT`, a writer takes **no lock up front**: it works on a snapshot and creates new row versions. Conflicts are detected at `COMMIT` (two transactions touching the same data); the loser gets an error and **must retry**. It pays off when writers mostly touch different rows; it costs you retry logic and some memory for row versions.

**8. When to choose what**
- Single app instance, CLI, desktop/mobile, edge, small–medium services → **SQLite embedded**.
- Several machines need one database, or you need replication → **server mode** (libSQL/sqld, rqlite) or Postgres.
- Many concurrent writers inside one process and you're OK with a young engine → **Turso**.

## Run

Needs Rust and a C compiler (for bundled SQLite).

```bash
cargo run --release -- embedded         # SQLite in-process
cargo run --release -- turso            # Turso in-process
cargo run --release -- server           # terminal A
cargo run --release -- client           # terminal B
cargo run --release -- concurrent       # 8 writers: SQLite lock vs Turso MVCC
```

## Experiments

1. **Latency ladder**: run `embedded`, `turso`, `client` and compare µs/op. The two in-process modes should be in the same league; HTTP is far slower per call.
2. **Concurrent writers**: run `concurrent`. SQLite serializes writers behind one lock. Turso lets them proceed in parallel and reports how many commits had to **retry** due to conflicts. Results depend on hardware and engine version, so run it a few times.
3. **Change contention**: in `src/bench.rs`, change `THREADS` / `PER_THREAD`, or make all writers update the *same* row instead of inserting. Conflicts (and retries) should rise.
4. **Shared server**: run two `client` terminals at once; both write to `server.db`. Embedded modes can't share a database across machines.
5. **Failure mode**: stop the server and run `client`. Embedded modes have no such failure.
6. **Many embedded processes, one file**: run `embedded` in two terminals. WAL + `busy_timeout` keep it working, but writes queue.
7. **Peek inside**: `ls -lh target/release/sqlite-modes *.db*`, then `sqlite3 embedded.db "select count(*) from notes"`. Turso writes SQLite-compatible files, so you can try opening `turso.db` with the `sqlite3` CLI too (it may fail or lag behind if Turso-specific features such as MVCC logs are in use).

## Layout

```
src/store.rs    NoteStore trait + EmbeddedStore (rusqlite) + RemoteStore (HTTP) + TursoStore (Turso)
src/server.rs   wraps EmbeddedStore in an HTTP API  ->  "SQLite as a backend"
src/bench.rs    concurrent-writers benchmark: SQLite single writer vs Turso MVCC
src/main.rs     modes: embedded | server | client | turso | concurrent
```
