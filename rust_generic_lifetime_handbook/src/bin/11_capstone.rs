//! Lesson 11 (capstone): a zero-copy `key = value` config parser.
//!
//! It combines borrowed structs (`'src`), generics, trait bounds,
//! `Cow`, custom errors and iterators.

use std::{borrow::Cow, collections::BTreeMap, error::Error, fmt, str::FromStr};

#[derive(Debug)]
enum ConfigError<'src> {
    /// Syntax errors borrow the offending text instead of copying it.
    Syntax { line: usize, text: &'src str },
    Missing(&'static str),
    Invalid { key: &'static str, value: String },
}

impl fmt::Display for ConfigError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { line, text } => write!(f, "line {line}: bad syntax: {text:?}"),
            Self::Missing(key) => write!(f, "missing key {key:?}"),
            Self::Invalid { key, value } => write!(f, "invalid value for {key:?}: {value:?}"),
        }
    }
}

impl Error for ConfigError<'_> {}

/// Every key and unescaped value is a slice of the source text.
struct Config<'src> {
    entries: BTreeMap<&'src str, Cow<'src, str>>,
}

impl<'src> Config<'src> {
    fn parse(source: &'src str) -> Result<Self, ConfigError<'src>> {
        let entries = source
            .lines()
            .enumerate()
            .map(|(i, raw)| (i + 1, raw.trim()))
            .filter(|(_, l)| !l.is_empty() && !l.starts_with('#'))
            .map(|(line, text)| {
                let (key, value) = text
                    .split_once('=')
                    .ok_or(ConfigError::Syntax { line, text })?;
                Ok((key.trim(), unescape(value.trim())))
            })
            // `collect` can build a `Result<BTreeMap<..>, E>` directly.
            .collect::<Result<_, _>>()?;
        Ok(Self { entries })
    }

    /// Generic typed getter. The error owns its data, so it is not tied
    /// to the source text: its lifetime parameter can be `'static`.
    fn get<T: FromStr>(&self, key: &'static str) -> Result<T, ConfigError<'static>> {
        let value = self.entries.get(key).ok_or(ConfigError::Missing(key))?;
        value.parse().map_err(|_| ConfigError::Invalid {
            key,
            value: value.to_string(),
        })
    }
}

/// Allocates only when the value really contains an escape.
fn unescape(value: &str) -> Cow<'_, str> {
    if value.contains("\\n") {
        Cow::Owned(value.replace("\\n", "\n"))
    } else {
        Cow::Borrowed(value)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let source = String::from(
        "# demo\nname = masterclass\nport = 8080\nverbose = true\nbanner = hi\\nthere\n",
    );

    // `?` into `Box<dyn Error>` needs a `'static` error. `ConfigError<'src>`
    // borrows `source`, so convert it to an owned message first.
    let config = Config::parse(&source).map_err(|e| e.to_string())?;

    let name: String = config.get("name")?;
    let port: u16 = config.get("port")?;
    let verbose = config.get::<bool>("verbose")?;
    let banner: String = config.get("banner")?;
    println!("{name} on :{port}, verbose={verbose}\n{banner}");

    if let Err(e) = config.get::<u8>("port") {
        println!("expected error: {e}");
    }
    if let Err(e) = Config::parse("oops") {
        println!("expected error: {e}");
    }
    Ok(())
}
