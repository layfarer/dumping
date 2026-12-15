//! 03: `Option` and `Result` combinators.
//!
//! Nested `if let` / `match` pyramids become flat chains of
//! `map`, `and_then`, `filter`, `ok`, `unwrap_or`, and `collect`.

use std::num::ParseIntError;

struct User {
    name: String,
}

// ---------- Task 1: parse an optional port, only accept >= 1024 ----------

fn parse_port_imperative(s: Option<&str>) -> Option<u16> {
    // Modern imperative (edition 2024 let chains). Already much flatter
    // than nested `if let`, but still a statement-based control flow.
    if let Some(text) = s
        && let Ok(p) = text.trim().parse::<u16>()
        && p >= 1024
    {
        return Some(p);
    }
    None
}

fn parse_port_functional(s: Option<&str>) -> Option<u16> {
    // Each step is one expression: and_then (fallible) -> filter (predicate).
    s.and_then(|t| t.trim().parse::<u16>().ok())
        .filter(|&p| p >= 1024)
}

// ---------- Task 2: display name with fallback ----------

fn display_name_imperative(user: Option<&User>) -> &str {
    match user {
        Some(u) => &u.name,
        None => "anonymous",
    }
}

fn display_name_functional(user: Option<&User>) -> &str {
    user.map(|u| u.name.as_str()).unwrap_or("anonymous")
}

// ---------- Task 3: parse all or fail on the first error ----------

fn parse_all_imperative(items: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    let mut out = Vec::with_capacity(items.len());
    for s in items {
        out.push(s.parse::<i32>()?);
    }
    Ok(out)
}

fn parse_all_functional(items: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    // `collect` into Result<Vec<_>, _> stops at the first Err.
    items.iter().map(|s| s.parse()).collect()
}

// ---------- Task 4: parse what we can, skip the rest ----------

fn parse_valid_imperative(items: &[&str]) -> Vec<i32> {
    let mut out = Vec::new();
    for s in items {
        if let Ok(n) = s.parse::<i32>() {
            out.push(n);
        }
    }
    out
}

fn parse_valid_functional(items: &[&str]) -> Vec<i32> {
    // `filter_map` = map + drop the None values.
    items.iter().filter_map(|s| s.parse().ok()).collect()
}

fn main() {
    println!(
        "port: {:?} vs {:?}",
        parse_port_imperative(Some(" 8080 ")),
        parse_port_functional(Some(" 8080 "))
    );
    println!(
        "port: {:?} vs {:?}",
        parse_port_imperative(Some("80")),
        parse_port_functional(Some("80"))
    );

    let user = User {
        name: "Long".to_string(),
    };
    println!(
        "name: {} vs {}",
        display_name_imperative(Some(&user)),
        display_name_functional(Some(&user))
    );
    println!(
        "name: {} vs {}",
        display_name_imperative(None),
        display_name_functional(None)
    );

    let good = ["1", "2", "3"];
    let bad = ["1", "x", "3"];
    println!(
        "parse all (good): {:?} vs {:?}",
        parse_all_imperative(&good),
        parse_all_functional(&good)
    );
    println!(
        "parse all (bad) : {:?} vs {:?}",
        parse_all_imperative(&bad),
        parse_all_functional(&bad)
    );
    println!(
        "parse valid     : {:?} vs {:?}",
        parse_valid_imperative(&bad),
        parse_valid_functional(&bad)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_agrees() {
        for s in [
            None,
            Some("80"),
            Some("8080"),
            Some(" 3000 "),
            Some("abc"),
            Some("99999"),
        ] {
            assert_eq!(parse_port_imperative(s), parse_port_functional(s));
        }
    }

    #[test]
    fn display_name_agrees() {
        let user = User { name: "A".into() };
        assert_eq!(
            display_name_imperative(Some(&user)),
            display_name_functional(Some(&user))
        );
        assert_eq!(display_name_imperative(None), display_name_functional(None));
    }

    #[test]
    fn parse_all_agrees() {
        for items in [&[][..], &["1", "2"], &["1", "x", "3"]] {
            assert_eq!(parse_all_imperative(items), parse_all_functional(items));
        }
    }

    #[test]
    fn parse_valid_agrees() {
        let items = ["1", "x", "3", "", "-4"];
        assert_eq!(
            parse_valid_imperative(&items),
            parse_valid_functional(&items)
        );
    }
}
