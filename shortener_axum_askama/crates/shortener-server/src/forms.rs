//! Request payloads (`application/x-www-form-urlencoded` and JSON)
use std::str::FromStr;

use serde::{Deserialize, Deserializer};

/// HTML forms send '""' for an untouched optional fields. Treat it as `None`.
pub fn empty_as_none<'de, D, T>(de: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr,
    T::Err: std::fmt::Display,
{
    let raw = Option::<String>::deserialize(de)?;
    match raw.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(s) => s.parse().map(Some).map_err(serde::de::Error::custom),
    }
}

#[derive(Debug, Deserialize)]
pub struct CredentialsForm {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateLinkForm {
    pub url: String,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub alias: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub ttl_days: Option<u32>,
}

#[derive(Debug, Deserialize, Default)]
pub struct ListParams {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub page: Option<u64>,
    #[serde(default)]
    pub per_page: Option<u64>,
}
