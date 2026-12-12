//! View models: what the (askama) templates render. They hold already
//! formatted strings, so templates stay free of logic.

use askama::Template;
use chrono::{DateTime, Utc};
use shortener_core::model::Link;
use url::Url;

fn fmt_time(t: DateTime<Utc>) -> String {
    t.format("%Y-%m-%d %H:%M UTC").to_string()
}

pub fn short_url(base: &Url, code: &str) -> String {
    format!("{}/{}", base.as_str().trim_end_matches('/'), code)
}

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexPage {
    pub user_email: Option<String>,
}

#[derive(Template)]
#[template(path = "login.html")]
pub struct LoginPage {
    pub user_email: Option<String>,
    pub email: String,
    pub error: Option<String>,
}

#[derive(Template)]
#[template(path = "register.html")]
pub struct RegisterPage {
    pub user_email: Option<String>,
    pub email: String,
    pub error: Option<String>,
}

#[derive(Template)]
#[template(path = "error.html")]
pub struct ErrorPage {
    pub user_email: Option<String>,
    pub status: u16,
    pub title: String,
    pub message: String,
}

#[derive(Template)]
#[template(path = "dashboard.html")]
pub struct DashboardPage {
    pub user_email: Option<String>,
    // Pre-rendered `<tr>` rows (see [`LinkRows`])
    pub rows_html: String,
}

/// One table row. `Template` also implements `Display`, so a row can be
/// embedded in other templates with `{{ row|safe }}`
#[derive(Template)]
#[template(path = "partials/link_row.html")]
pub struct LinkRow {
    pub id: i64,
    pub short_url: String,
    pub target_url: String,
    pub clicks: i64,
    pub created: String,
    pub expires: Option<String>,
    pub expired: bool,
}

impl LinkRow {
    pub fn new(link: &Link, base: &Url) -> Self {
        Self {
            id: link.id,
            short_url: short_url(base, &link.code),
            target_url: link.target_url.clone(),
            clicks: link.click_count,
            created: fmt_time(link.created_at),
            expires: link.expires_at.map(fmt_time),
            expired: link.is_expired_at(Utc::now()),
        }
    }
}

/// A batch of rows plus an optional "load more" sentinel (infinite scroll).
#[derive(Template)]
#[template(path = "partials/link_rows.html")]
pub struct LinkRows {
    pub rows: Vec<LinkRow>,
    pub next_page: Option<u64>,
    pub q: String,
    pub first_page: bool,
}

#[derive(Template)]
#[template(path = "partials/form_error.html")]
pub struct FormError {
    pub message: String,
}
