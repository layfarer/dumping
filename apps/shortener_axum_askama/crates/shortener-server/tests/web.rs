//! End-to-end tests: the real router, real services, real SQLite (temp file).
//! Requests are sent in-process with `tower::ServiceExt::oneshot` (no sockets).
use std::{net::SocketAddr, time::Duration};

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{HeaderValue, Method, Request, Response, StatusCode, header},
};
use chrono::Utc;
use http_body_util::BodyExt;
use shortener_core::model::NewLink;
use shortener_dal::{Database, DatabaseConfig, Repositories};
use shortener_server::{AppState, Config, routes};
use tempfile::TempDir;
use tower::ServiceExt;

struct TestApp {
    router: Router,
    repos: Repositories,
    _dir: TempDir,
}

impl TestApp {
    async fn new() -> Self {
        Self::with_config(|_| {}).await
    }

    async fn with_config(tweak: impl FnOnce(&mut Config)) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut config = Config {
            database_url: format!("sqlite://{}?mode=rwc", dir.path().join("t.db").display()),
            click_flush: Duration::from_millis(30),
            // Generous limits by default; individual tests tighten them.
            rate_general_per_sec: 1000,
            rate_general_burst: 1000,
            rate_auth_per_min: 1000,
            rate_write_per_min: 1000,
            ..Config::default()
        };
        tweak(&mut config);

        let db = Database::connect(&DatabaseConfig {
            url: config.database_url.clone(),
            max_connections: 4,
        })
        .await
        .unwrap();
        db.migrate().await.unwrap();
        let repos = db.repositories().await;
        let (state, worker) = AppState::build(repos.clone(), config);
        tokio::spawn(worker.run());
        Self {
            router: routes::router(state),
            repos,
            _dir: dir,
        }
    }

    async fn send(&self, req: Request<Body>) -> Response<Body> {
        self.router.clone().oneshot(req).await.unwrap()
    }

    async fn get(&self, uri: &str, cookie: Option<&str>) -> Response<Body> {
        self.send(build(Method::GET, uri, None, cookie, false, None))
            .await
    }

    async fn post_form(
        &self,
        uri: &str,
        body: &str,
        cookie: Option<&str>,
        htmx: bool,
    ) -> Response<Body> {
        self.send(build(
            Method::POST,
            uri,
            Some(("application/x-www-form-urlencoded", body)),
            cookie,
            htmx,
            None,
        ))
        .await
    }

    async fn post_json(&self, uri: &str, body: &str, cookie: Option<&str>) -> Response<Body> {
        self.send(build(
            Method::POST,
            uri,
            Some(("application/json", body)),
            cookie,
            false,
            None,
        ))
        .await
    }

    /// Registers a user and returns its session cookie (`sid=...`).
    async fn register(&self, email: &str) -> String {
        let res = self
            .post_form(
                "/register",
                &format!("email={email}&password=correct-horse-battery"),
                None,
                false,
            )
            .await;
        assert_eq!(
            res.status(),
            StatusCode::SEE_OTHER,
            "registration should redirect"
        );
        session_cookie(&res).expect("registration sets a session cookie")
    }

    /// Creates a link through the htmx endpoint and returns the short code.
    async fn create_link(&self, cookie: &str, url: &str, alias: &str) -> String {
        let body = format!("url={}&alias={alias}&ttl_days=", urlencode(url));
        let res = self.post_form("/links", &body, Some(cookie), true).await;
        assert_eq!(res.status(), StatusCode::CREATED, "link creation failed");
        let html = body_string(res).await;
        assert!(
            html.contains("<tr id=\"link-"),
            "expected a table row, got: {html}"
        );
        alias.to_owned()
    }
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn build(
    method: Method,
    uri: &str,
    body: Option<(&str, &str)>,
    cookie: Option<&str>,
    htmx: bool,
    origin: Option<&str>,
) -> Request<Body> {
    let mut b = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::HOST, "localhost:3000");
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    if htmx {
        b = b.header("HX-Request", "true");
    }
    if let Some(o) = origin {
        b = b.header(header::ORIGIN, o);
    }
    match body {
        Some((ct, data)) => b
            .header(header::CONTENT_TYPE, ct)
            .body(Body::from(data.to_owned()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    }
}

async fn body_string(res: Response<Body>) -> String {
    String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
}

fn header_str<'a>(res: &'a Response<Body>, name: &str) -> Option<&'a str> {
    res.headers().get(name).and_then(|v| v.to_str().ok())
}

fn session_cookie(res: &Response<Body>) -> Option<String> {
    res.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find(|c| c.starts_with("sid=") && !c.starts_with("sid=;"))
        .map(|c| c.split(';').next().unwrap().to_owned())
}

// ---------------------------------------------------------------------------
// infrastructure
// ---------------------------------------------------------------------------

#[tokio::test]
async fn health_and_security_headers() {
    let app = TestApp::new().await;
    let res = app.get("/healthz", None).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(
        header_str(&res, "content-security-policy")
            .unwrap()
            .contains("script-src 'self'")
    );
    assert_eq!(header_str(&res, "x-content-type-options"), Some("nosniff"));
    assert_eq!(header_str(&res, "x-frame-options"), Some("DENY"));
    assert!(
        header_str(&res, "x-request-id").is_some(),
        "request id is echoed back"
    );
    assert_eq!(body_string(res).await, "ok");
}

#[tokio::test]
async fn static_assets_are_served() {
    let app = TestApp::new().await;
    let js = app.get("/static/htmx.min.js", None).await;
    assert_eq!(js.status(), StatusCode::OK);
    assert!(
        header_str(&js, "content-type")
            .unwrap()
            .starts_with("text/javascript")
    );
    assert_eq!(
        app.get("/static/app.js", None).await.status(),
        StatusCode::OK
    );
    assert_eq!(
        app.get("/static/style.css", None).await.status(),
        StatusCode::OK
    );
    assert_eq!(
        app.get("/static/nope.js", None).await.status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn landing_page_renders() {
    let app = TestApp::new().await;
    let res = app.get("/", None).await;
    assert_eq!(res.status(), StatusCode::OK);
    let html = body_string(res).await;
    assert!(html.contains("Short links. Fast redirects."));
    assert!(html.contains("/static/htmx.min.js"));
}

// ---------------------------------------------------------------------------
// auth
// ---------------------------------------------------------------------------

#[tokio::test]
async fn register_sets_hardened_cookie_and_unlocks_dashboard() {
    let app = TestApp::new().await;

    // Anonymous users are bounced to the login page.
    let res = app.get("/dashboard", None).await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    assert_eq!(header_str(&res, "location"), Some("/login"));

    let res = app
        .post_form(
            "/register",
            "email=Alice%40Example.com&password=correct-horse-battery",
            None,
            false,
        )
        .await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    assert_eq!(header_str(&res, "location"), Some("/dashboard"));
    let set_cookie = header_str(&res, "set-cookie").unwrap().to_owned();
    assert!(set_cookie.contains("HttpOnly"), "{set_cookie}");
    assert!(set_cookie.contains("SameSite=Lax"), "{set_cookie}");
    assert!(set_cookie.contains("Path=/"), "{set_cookie}");
    assert!(set_cookie.contains("Max-Age="), "{set_cookie}");

    let cookie = session_cookie(&res).unwrap();
    let res = app.get("/dashboard", Some(&cookie)).await;
    assert_eq!(res.status(), StatusCode::OK);
    let html = body_string(res).await;
    assert!(html.contains("Your links"));
    assert!(
        html.contains("alice@example.com"),
        "e-mail is normalised and shown in the nav"
    );
}

#[tokio::test]
async fn register_validation_and_duplicates_rerender_the_form() {
    let app = TestApp::new().await;

    let res = app
        .post_form(
            "/register",
            "email=not-an-email&password=correct-horse-battery",
            None,
            false,
        )
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body_string(res).await.contains("valid email"));

    let res = app
        .post_form("/register", "email=a%40b.co&password=short", None, false)
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body_string(res).await.contains("at least 8"));

    app.register("dup%40example.com").await;
    let res = app
        .post_form(
            "/register",
            "email=dup%40example.com&password=correct-horse-battery",
            None,
            false,
        )
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body_string(res).await.contains("already exists"));
}

#[tokio::test]
async fn login_logout_cycle() {
    let app = TestApp::new().await;
    app.register("bob%40example.com").await;

    let res = app
        .post_form(
            "/login",
            "email=bob%40example.com&password=wrong-password",
            None,
            false,
        )
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(session_cookie(&res).is_none());
    assert!(
        body_string(res)
            .await
            .contains("invalid email or password")
    );

    let res = app
        .post_form(
            "/login",
            "email=bob%40example.com&password=correct-horse-battery",
            None,
            false,
        )
        .await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    let cookie = session_cookie(&res).unwrap();
    assert_eq!(
        app.get("/dashboard", Some(&cookie)).await.status(),
        StatusCode::OK
    );

    // Logged-in users skip the login page.
    assert_eq!(
        app.get("/login", Some(&cookie)).await.status(),
        StatusCode::SEE_OTHER
    );

    let res = app.post_form("/logout", "", Some(&cookie), false).await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        app.get("/dashboard", Some(&cookie)).await.status(),
        StatusCode::SEE_OTHER,
        "the old cookie must be dead after logout"
    );
}

#[tokio::test]
async fn forged_or_garbage_cookies_are_rejected() {
    let app = TestApp::new().await;
    for cookie in ["sid=garbage", "sid=", "other=1"] {
        let res = app.get("/dashboard", Some(cookie)).await;
        assert_eq!(res.status(), StatusCode::SEE_OTHER, "cookie {cookie:?}");
    }
}

#[tokio::test]
async fn htmx_requests_without_session_get_hx_redirect() {
    let app = TestApp::new().await;
    let res = app
        .post_form("/links", "url=https%3A%2F%2Fexample.com", None, true)
        .await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(header_str(&res, "hx-redirect"), Some("/login"));
}

// ---------------------------------------------------------------------------
// links + redirects
// ---------------------------------------------------------------------------

#[tokio::test]
async fn create_link_then_redirect_and_count_click() {
    let app = TestApp::new().await;
    let cookie = app.register("c%40example.com").await;

    let code = app
        .create_link(&cookie, "https://example.com/some/path?x=1", "my-link")
        .await;

    let res = app
        .send(build(
            Method::GET,
            &format!("/{code}"),
            None,
            None,
            false,
            None,
        ))
        .await;
    assert_eq!(res.status(), StatusCode::TEMPORARY_REDIRECT);
    assert_eq!(
        header_str(&res, "location"),
        Some("https://example.com/some/path?x=1")
    );

    // The click is written by the background worker; poll until it lands.
    let mut clicks = 0;
    for _ in 0..100 {
        clicks = app
            .repos
            .links
            .find_by_code(&code)
            .await
            .unwrap()
            .unwrap()
            .click_count;
        if clicks == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(clicks, 1, "click should be flushed asynchronously");
}

#[tokio::test]
async fn generated_codes_work_via_json_api() {
    let app = TestApp::new().await;
    let cookie = app.register("api%40example.com").await;

    let res = app
        .post_json(
            "/api/v1/links",
            r#"{"url":"https://rust-lang.org","ttl_days":7}"#,
            Some(&cookie),
        )
        .await;
    assert_eq!(res.status(), StatusCode::CREATED);
    let json: serde_json::Value = serde_json::from_str(&body_string(res).await).unwrap();
    let code = json["code"].as_str().unwrap().to_owned();
    assert_eq!(code.len(), 7);
    assert_eq!(json["short_url"], format!("http://localhost:3000/{code}"));
    assert!(json["expires_at"].is_string());

    let res = app.get(&format!("/{code}"), None).await;
    assert_eq!(res.status(), StatusCode::TEMPORARY_REDIRECT);

    let res = app.get("/api/v1/links", Some(&cookie)).await;
    assert_eq!(res.status(), StatusCode::OK);
    let list: serde_json::Value = serde_json::from_str(&body_string(res).await).unwrap();
    assert_eq!(list["total"], 1);
    assert_eq!(list["items"][0]["code"], code);
}

#[tokio::test]
async fn api_errors_are_json() {
    let app = TestApp::new().await;

    let res = app
        .post_json("/api/v1/links", r#"{"url":"https://example.com"}"#, None)
        .await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert!(body_string(res).await.contains("authentication required"));

    let cookie = app.register("e%40example.com").await;
    let res = app
        .post_json(
            "/api/v1/links",
            r#"{"url":"ftp://example.com"}"#,
            Some(&cookie),
        )
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body_string(res).await.contains("http"));
}

#[tokio::test]
async fn link_validation_errors_are_retargeted_fragments() {
    let app = TestApp::new().await;
    let cookie = app.register("v%40example.com").await;

    let res = app
        .post_form(
            "/links",
            "url=javascript%3Aalert(1)&alias=&ttl_days=",
            Some(&cookie),
            true,
        )
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(header_str(&res, "hx-retarget"), Some("#create-error"));
    assert_eq!(header_str(&res, "hx-reswap"), Some("innerHTML"));
    assert!(body_string(res).await.contains("Only http"));

    // Reserved alias.
    let res = app
        .post_form(
            "/links",
            "url=https%3A%2F%2Fexample.com&alias=login&ttl_days=",
            Some(&cookie),
            true,
        )
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body_string(res).await.contains("reserved"));

    // Pointing back at this very service is refused (redirect loops).
    let res = app
        .post_form(
            "/links",
            "url=http%3A%2F%2Flocalhost%3A3000%2Fabc&alias=&ttl_days=",
            Some(&cookie),
            true,
        )
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body_string(res).await.contains("points back"));

    // Alias already taken.
    app.create_link(&cookie, "https://example.com", "taken")
        .await;
    let res = app
        .post_form(
            "/links",
            "url=https%3A%2F%2Fother.com&alias=taken&ttl_days=",
            Some(&cookie),
            true,
        )
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body_string(res).await.contains("already taken"));

    // Bad expiry.
    let res = app
        .post_form(
            "/links",
            "url=https%3A%2F%2Fexample.com&alias=&ttl_days=0",
            Some(&cookie),
            true,
        )
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn unknown_and_implausible_codes_are_404() {
    let app = TestApp::new().await;
    for path in [
        "/nope123",
        "/a%2Fb",
        "/this-code-is-way-too-long-to-ever-exist-0123456789",
    ] {
        let res = app.get(path, None).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{path}");
        assert!(body_string(res).await.contains("404 NOT_FOUND"));
    }
}

#[tokio::test]
async fn expired_links_return_410() {
    let app = TestApp::new().await;
    app.register("x%40example.com").await;
    let user = app
        .repos
        .users
        .find_credentials_by_email("x@example.com")
        .await
        .unwrap()
        .unwrap()
        .user;
    app.repos
        .links
        .create(NewLink {
            code: "oldlink".into(),
            target_url: "https://example.com".into(),
            user_id: user.id,
            expires_at: Some(Utc::now() - chrono::Duration::seconds(1)),
        })
        .await
        .unwrap();
    assert_eq!(app.get("/oldlink", None).await.status(), StatusCode::GONE);
}

#[tokio::test]
async fn cache_is_invalidated_on_create_and_delete() {
    let app = TestApp::new().await;
    let cookie = app.register("cache%40example.com").await;

    // 1. Negative caching: a miss is remembered...
    assert_eq!(
        app.get("/fresh", None).await.status(),
        StatusCode::NOT_FOUND
    );
    // ...but creating the link must make it resolvable *immediately*.
    app.create_link(&cookie, "https://example.com/fresh", "fresh")
        .await;
    assert_eq!(
        app.get("/fresh", None).await.status(),
        StatusCode::TEMPORARY_REDIRECT
    );

    // 2. Positive caching: the hit is cached, deleting must evict it.
    let link = app
        .repos
        .links
        .find_by_code("fresh")
        .await
        .unwrap()
        .unwrap();
    let res = app
        .send(build(
            Method::DELETE,
            &format!("/links/{}", link.id),
            None,
            Some(&cookie),
            true,
            None,
        ))
        .await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        app.get("/fresh", None).await.status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn users_cannot_delete_each_others_links() {
    let app = TestApp::new().await;
    let alice = app.register("alice%40example.com").await;
    let mallory = app.register("mallory%40example.com").await;
    app.create_link(&alice, "https://example.com", "alices")
        .await;
    let link = app
        .repos
        .links
        .find_by_code("alices")
        .await
        .unwrap()
        .unwrap();

    let res = app
        .send(build(
            Method::DELETE,
            &format!("/links/{}", link.id),
            None,
            Some(&mallory),
            true,
            None,
        ))
        .await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert!(
        app.repos
            .links
            .find_by_code("alices")
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn htmx_list_search_and_infinite_scroll() {
    let app = TestApp::new().await;
    let cookie = app.register("list%40example.com").await;
    let user = app
        .repos
        .users
        .find_credentials_by_email("list@example.com")
        .await
        .unwrap()
        .unwrap()
        .user;
    for i in 0..25 {
        let target = if i == 3 {
            "https://needle.example/x".to_owned()
        } else {
            format!("https://example.com/{i}")
        };
        app.repos
            .links
            .create(NewLink {
                code: format!("code{i:02}"),
                target_url: target,
                user_id: user.id,
                expires_at: None,
            })
            .await
            .unwrap();
    }

    // The dashboard renders page 1 (20 rows) plus a "load more" sentinel.
    let html = body_string(app.get("/dashboard", Some(&cookie)).await).await;
    assert_eq!(html.matches("<tr id=\"link-").count(), 20);
    assert!(html.contains("hx-get=\"/links?page=2&amp;q=\""));

    // Page 2 has the remaining 5 and no sentinel.
    let res = app
        .send(build(
            Method::GET,
            "/links?page=2&q=",
            None,
            Some(&cookie),
            true,
            None,
        ))
        .await;
    let html = body_string(res).await;
    assert_eq!(html.matches("<tr id=\"link-").count(), 5);
    assert!(!html.contains("class=\"more\""));

    // Search.
    let res = app
        .send(build(
            Method::GET,
            "/links?q=needle",
            None,
            Some(&cookie),
            true,
            None,
        ))
        .await;
    let html = body_string(res).await;
    assert_eq!(html.matches("<tr id=\"link-").count(), 1);
    assert!(html.contains("needle.example"));

    let res = app
        .send(build(
            Method::GET,
            "/links?q=zzzzzz",
            None,
            Some(&cookie),
            true,
            None,
        ))
        .await;
    assert!(body_string(res).await.contains("No links match"));

    // Direct (non-htmx) navigation to the fragment endpoint goes to the dashboard.
    let res = app.get("/links", Some(&cookie)).await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn user_input_is_html_escaped() {
    let app = TestApp::new().await;
    // Invalid e-mail -> the form is re-rendered and echoes the input back into an attribute.
    let payload = urlencode("\"><script>alert(1)</script>");
    let res = app
        .post_form(
            "/register",
            &format!("email={payload}&password=correct-horse-battery"),
            None,
            false,
        )
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let html = body_string(res).await;
    assert!(
        !html.contains("<script>alert(1)"),
        "user input must be escaped: {html}"
    );
    assert!(
        html.contains("&#60;script&#62;") || html.contains("&lt;script&gt;"),
        "escaped form expected: {html}"
    );

    // Markup-looking e-mails are rejected outright.
    let res = app
        .post_form(
            "/register",
            "email=%3Cb%3E%40example.com&password=correct-horse-battery",
            None,
            false,
        )
        .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

// ---------------------------------------------------------------------------
// rate limiting + CSRF
// ---------------------------------------------------------------------------

#[tokio::test]
async fn login_attempts_are_rate_limited() {
    let app = TestApp::with_config(|c| c.rate_auth_per_min = 3).await;
    for _ in 0..3 {
        let res = app
            .post_form(
                "/login",
                "email=a%40b.co&password=whatever-pass",
                None,
                false,
            )
            .await;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
    let res = app
        .post_form(
            "/login",
            "email=a%40b.co&password=whatever-pass",
            None,
            false,
        )
        .await;
    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
    let retry: u64 = header_str(&res, "retry-after").unwrap().parse().unwrap();
    assert!(retry >= 1);

    // Reading pages is not affected by the stricter *auth* limiter.
    assert_eq!(app.get("/login", None).await.status(), StatusCode::OK);
}

#[tokio::test]
async fn limits_are_per_client_ip() {
    let app = TestApp::with_config(|c| {
        c.rate_general_per_sec = 1;
        c.rate_general_burst = 2;
    })
    .await;
    let from = |ip: &str| {
        let mut req = build(Method::GET, "/healthz", None, None, false, None);
        req.extensions_mut().insert(ConnectInfo(
            format!("{ip}:5555").parse::<SocketAddr>().unwrap(),
        ));
        req
    };
    assert_eq!(app.send(from("10.0.0.1")).await.status(), StatusCode::OK);
    assert_eq!(app.send(from("10.0.0.1")).await.status(), StatusCode::OK);
    assert_eq!(
        app.send(from("10.0.0.1")).await.status(),
        StatusCode::TOO_MANY_REQUESTS
    );
    // Another client still has its full burst.
    assert_eq!(app.send(from("10.0.0.2")).await.status(), StatusCode::OK);
}

#[tokio::test]
async fn forwarded_for_is_only_trusted_when_configured() {
    let make = |xff: &str| {
        let mut req = build(Method::GET, "/healthz", None, None, false, None);
        req.headers_mut()
            .insert("x-forwarded-for", HeaderValue::from_str(xff).unwrap());
        req.extensions_mut()
            .insert(ConnectInfo("192.0.2.1:1".parse::<SocketAddr>().unwrap()));
        req
    };

    // Untrusted: spoofing X-Forwarded-For must not buy extra quota.
    let app = TestApp::with_config(|c| {
        c.rate_general_per_sec = 1;
        c.rate_general_burst = 1;
    })
    .await;
    assert_eq!(app.send(make("1.1.1.1")).await.status(), StatusCode::OK);
    assert_eq!(
        app.send(make("2.2.2.2")).await.status(),
        StatusCode::TOO_MANY_REQUESTS
    );

    // Trusted proxy: the forwarded address identifies the client.
    let app = TestApp::with_config(|c| {
        c.rate_general_per_sec = 1;
        c.rate_general_burst = 1;
        c.trust_proxy = true;
    })
    .await;
    assert_eq!(app.send(make("1.1.1.1")).await.status(), StatusCode::OK);
    assert_eq!(app.send(make("2.2.2.2")).await.status(), StatusCode::OK);
}

#[tokio::test]
async fn cross_origin_posts_are_blocked() {
    let app = TestApp::new().await;
    let form = Some((
        "application/x-www-form-urlencoded",
        "email=a%40b.co&password=whatever-pass",
    ));

    let evil = build(
        Method::POST,
        "/login",
        form,
        None,
        false,
        Some("http://evil.example"),
    );
    assert_eq!(app.send(evil).await.status(), StatusCode::FORBIDDEN);

    let null_origin = build(Method::POST, "/login", form, None, false, Some("null"));
    assert_eq!(app.send(null_origin).await.status(), StatusCode::FORBIDDEN);

    let same = build(
        Method::POST,
        "/login",
        form,
        None,
        false,
        Some("http://localhost:3000"),
    );
    assert_eq!(
        app.send(same).await.status(),
        StatusCode::UNPROCESSABLE_ENTITY,
        "same origin passes the guard"
    );

    // Safe methods are never blocked.
    let get = build(
        Method::GET,
        "/",
        None,
        None,
        false,
        Some("http://evil.example"),
    );
    assert_eq!(app.send(get).await.status(), StatusCode::OK);
}

#[tokio::test]
async fn oversized_bodies_are_rejected() {
    let app = TestApp::new().await;
    let huge = format!("email=a%40b.co&password={}", "x".repeat(20_000));
    let res = app.post_form("/login", &huge, None, false).await;
    assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
}
