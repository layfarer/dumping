//! Input validation and normalization.
use url::Url;

use crate::{CoreError, CoreResult};

pub const MAX_URL_LEN: usize = 2048;
pub const MIN_ALIAS_LEN: usize = 3;
pub const MAX_ALIAS_LEN: usize = 32;
pub const MIN_PASSWORD_LEN: usize = 8;
pub const MAX_PASSWORD_LEN: usize = 128;

/// Paths owned by the application. A custom alias must never shadow them.
pub const RESERVED_CODES: &[&str] = &[
    "api",
    "static",
    "login",
    "logout",
    "register",
    "dashboard",
    "links",
    "healthz",
    "admin",
    "favicon.ico",
    "robots.txt",
];

/// Characters allowed in the local part (RFC 5322 "atext" plus the dot).
fn is_local_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "!#$%&'*+-/=?^_`{|}~.".contains(c)
}

fn is_valid_domain(domain: &str) -> bool {
    let labels: Vec<&str> = domain.split('.').collect();
    domain.len() <= 253
        && labels.len() >= 2
        && labels.iter().all(|l| {
            (1..=63).contains(&l.len())
                && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && !l.starts_with('-')
                && !l.ends_with('-')
        })
}

pub fn validate_password(password: &str) -> CoreResult<()> {
    let len = password.chars().count();
    if len < MIN_PASSWORD_LEN {
        Err(CoreError::validation(format!(
            "password mut be at least {MIN_PASSWORD_LEN} characters"
        )))
    } else if len > MAX_PASSWORD_LEN {
        Err(CoreError::validation(format!(
            "password mut be at most {MAX_PASSWORD_LEN} characters"
        )))
    } else {
        Ok(())
    }
}

/// Trim, lowercase and validate an email address
pub fn normalize_email(raw: &str) -> CoreResult<String> {
    let email = raw.trim().to_lowercase();
    let valid = email.len() <= 254
        && email.split_once('@').is_some_and(|(local, domain)| {
            (1..=64).contains(&local.len())
                && local.chars().all(is_local_char)
                && !local.starts_with('.')
                && !local.ends_with('.')
                && !local.contains("..")
                && is_valid_domain(domain)
        });

    valid
        .then_some(email)
        .ok_or_else(|| CoreError::validation("please enter a valid email address"))
}

/// Parse a target URL. Only absolute `http(s)` URLs with a host are allowed.
/// `own_host` (the host this service runs on) is rejected to prevent redirect loop.
pub fn validate_target_url(raw: &str, own_host: Option<&str>) -> CoreResult<Url> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(CoreError::validation("please anter a URL"));
    }
    if raw.len() > MAX_URL_LEN {
        return Err(CoreError::validation(format!(
            "URL is too long (max {MAX_URL_LEN} characters)"
        )));
    }
    let url = Url::parse(raw)
        .map_err(|_| CoreError::validation("that does not look like a valid URL."))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(CoreError::validation(
            "Only http:// and https:// URLs are supported",
        ));
    }
    let Some(host) = url.host_str() else {
        return Err(CoreError::validation("The URL must contain a host name"));
    };
    if !url.username().is_empty() || url.password().is_some() {
        return Err(CoreError::validation(
            "URLs with embedded credentials are not allowed",
        ));
    }
    if own_host.is_some_and(|own| own.eq_ignore_ascii_case(host)) {
        return Err(CoreError::validation(
            "you cannot shorten a link that points back to this service",
        ));
    }

    Ok(url)
}

/// Cheap syntactic check used on the redirect hot path: anything that could
/// never be a stored code is rejected before touching the cache or DB.
pub fn is_plausible_code(code: &str) -> bool {
    (1..=MAX_ALIAS_LEN).contains(&code.len())
        && code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Validates a user-chosen alias (custom short code).
pub fn validate_alias(alias: &str) -> CoreResult<()> {
    let len = alias.len();
    if !(MIN_ALIAS_LEN..=MAX_ALIAS_LEN).contains(&len) {
        return Err(CoreError::validation(format!(
            "alias mut be {MIN_ALIAS_LEN}-{MAX_ALIAS_LEN} characters long"
        )));
    }
    if !alias
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(CoreError::validation(
            "alias may only contain letters, digits, '-' or '_'",
        ));
    }
    if RESERVED_CODES.iter().any(|r| r.eq_ignore_ascii_case(alias)) {
        return Err(CoreError::validation(
            "this alias is reserved. Please choose another one",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_is_normalized() {
        assert_eq!(
            normalize_email("  Foo@Example.COM ").unwrap(),
            "foo@example.com"
        );
    }

    #[test]
    fn good_emails_are_accepted() {
        for ok in [
            "first.last+tag@sub.example.co",
            "o'brien@example.com",
            "a@b.io",
            "x_y-z@my-host.example",
        ] {
            assert!(normalize_email(ok).is_ok(), "{ok} should be valid");
        }
    }

    #[test]
    fn bad_emails_are_rejected() {
        for bad in [
            "",
            "foo",
            "foo@",
            "@bar.com",
            "a b@c.com",
            "a@b",
            "a@@b.com",
            "a@.com",
            "<script>alert(1)</script>@example.com",
            "\"quoted\"@example.com",
            "a..b@c.com",
            ".a@b.com",
            "a.@b.com",
            "a@-b.com",
            "a@b-.com",
            "a@b..com",
            "a@b.com.",
            "ünï@example.com",
        ] {
            assert!(normalize_email(bad).is_err(), "{bad} should be invalid");
        }
    }

    #[test]
    fn password_length_rules() {
        assert!(validate_password("short").is_err());
        assert!(validate_password("long-enough").is_ok());
        assert!(validate_password(&"x".repeat(129)).is_err());
    }

    #[test]
    fn urls() {
        assert!(validate_target_url("https://example.com/a?b=c#d", None).is_ok());
        assert!(validate_target_url("http://localhost:3000", None).is_ok());
        for bad in [
            "",
            "example.com",
            "ftp://example.com",
            "javascript:alert(1)",
            "https://user:pw@example.com",
            "http://",
        ] {
            assert!(
                validate_target_url(bad, None).is_err(),
                "{bad} should be invalid"
            );
        }
        assert!(validate_target_url(&format!("https://e.com/{}", "a".repeat(2100)), None).is_err());
    }

    #[test]
    fn own_host_is_rejected() {
        assert!(validate_target_url("https://Sho.rt/abc", Some("sho.rt")).is_err());
        assert!(validate_target_url("https://other.rt/abc", Some("sho.rt")).is_ok());
    }

    #[test]
    fn plausible_codes() {
        assert!(is_plausible_code("abc123"));
        assert!(!is_plausible_code(""));
        assert!(!is_plausible_code("a/b"));
        assert!(!is_plausible_code(&"x".repeat(33)));
    }

    #[test]
    fn aliases() {
        assert!(validate_alias("my-link_1").is_ok());
        for bad in ["ab", "has space", "ünï", "login", "API", &"x".repeat(33)] {
            assert!(validate_alias(bad).is_err(), "{bad} should be invalid");
        }
    }
}
