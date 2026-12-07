#[derive(Debug, PartialEq, Eq)]
pub enum Value {
    Boolean(bool),
    Nill,
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Boolean(b) => write!(f, "{b}"),
            Self::Nill => f.write_str("nil"),
        }
    }
}
