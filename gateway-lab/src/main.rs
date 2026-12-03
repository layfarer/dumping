use std::env;
use std::sync::Arc;
use std::time::Duration;

use axum::{
    Json, Router,
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use redis::{AsyncCommands, Script, aio::ConnectionManager};
use serde_json::{Value, json};

#[derive(Clone)]
struct AppState {
    redis: ConnectionManager, // cheap clone, auto reconnect
    instance: Arc<String>,    // see which instance a request goes in
    script: Arc<Script>,      // built once, avoids re-hashing the Lua source per request
    limit: i64,               // max requests allowed...
    window_secs: u64,         // ...in how many seconds
}

#[tokio::main]
async fn main() {
    let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".into());
    let port = env::var("PORT").unwrap_or_else(|_| "3000".into());
    let instance = env::var("INSTANCE_ID").unwrap_or_else(|_| "local".into());

    let client = redis::Client::open(redis_url).expect("Bad REDIS_URL");
    let redis = ConnectionManager::new(client)
        .await
        .expect("cannot connect redis");

    let state = AppState {
        redis,
        instance: Arc::new(instance),
        script: Arc::new(Script::new(LUA)),
        limit: 5,
        window_secs: 10,
    };

    let app = Router::new()
        .route("/limited", get(root))
        .route_layer(middleware::from_fn_with_state(state.clone(), rate_limit))
        .route("/", get(root))
        .route("/health", get(|| async { "ok" }))
        .route("/hits", get(hits))
        .route("/slow", get(slow))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .unwrap();
    println!("listening on :{port}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

// ---------- Handlers ----------
async fn root(State(st): State<AppState>) -> Json<Value> {
    Json(json!({ "msg": "hello", "served_by": *st.instance }))
}

async fn hits(State(st): State<AppState>) -> Result<Json<Value>, StatusCode> {
    let mut conn = st.redis.clone();
    let n: i64 = conn.incr("hits", 1).await.map_err(|e| {
        eprintln!("redis error in /hits: {e}");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok(Json(json!({ "served_by": *st.instance, "total_hits": n })))
}

async fn slow(State(st): State<AppState>) -> Json<Value> {
    let mut conn = st.redis.clone();
    let cached: Option<String> = conn.get("cache:slow").await.unwrap_or(None);
    if let Some(v) = cached {
        return Json(json!({ "served_by": *st.instance, "cache": "HIT", "value": v }));
    }
    // Simulate DB work
    tokio::time::sleep(Duration::from_secs(2)).await;
    let value = "expensive-result".to_string();
    let _: redis::RedisResult<()> = conn.set_ex("cache:slow", &value, 10).await;
    Json(json!({ "served_by": *st.instance, "cache": "MISS", "value": value}))
}

// ---------- Rate limiter (fixed windows, Redis + Lua) ----------

// Lua run atomically in Redis: prevent race between INCR and EXPIRE
const LUA: &str = r#"
local c = redis.call('INCR', KEYS[1])
if c == 1 then redis.call('EXPIRE', KEYS[1], ARGV[1]) end
return {c, redis.call('TTL', KEYS[1])}
"#;

async fn rate_limit(
    State(st): State<AppState>,
    headers: HeaderMap,
    req: Request,
    next: Next,
) -> Response {
    // Trust only the LAST entry of X-Forwarded-For: it is the one our own proxy wrote.
    // Everything before it is client-controlled and can be spoofed.
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.rsplit(',').next())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into());

    let mut conn = st.redis.clone();
    let res: redis::RedisResult<(i64, i64)> = st
        .script
        .key(format!("rl:{ip}"))
        .arg(st.window_secs)
        .invoke_async(&mut conn)
        .await;

    match res {
        Ok((count, ttl)) if count > st.limit => {
            let mut r = (StatusCode::TOO_MANY_REQUESTS, "rate limit exceeded\n").into_response();
            r.headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(ttl.max(1) as u64));
            r
        }
        Ok((count, _)) => {
            let mut r = next.run(req).await;
            let remaining = (st.limit - count).max(0);
            r.headers_mut()
                .insert("x-ratelimit-remaining", HeaderValue::from(remaining as u64));
            r
        }
        // Redis dies: "fail open" or "fail closed" is architectural decision
        Err(e) => {
            eprintln!("rate limiter error (failing open): {e}");
            next.run(req).await
        }
    }
}

// PID 1 in a container has no default signal action, so SIGTERM must be handled explicitly.
// Without this, `docker compose down` waits 10s and then SIGKILLs the process.
async fn shutdown_signal() {
    use tokio::signal::unix::{SignalKind, signal};

    let mut term = signal(SignalKind::terminate()).expect("install SIGTERM handler");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
    println!("shutting down");
}
