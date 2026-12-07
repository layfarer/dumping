use crate::token::Token;

#[derive(Debug, PartialEq)]
pub enum Expression {
    Literal(Literal),
    Group(Box<Self>),
    Unary {
        operator: Token,
        right: Box<Self>,
    },
    Binary {
        operator: Token,
        left: Box<Self>,
        right: Box<Self>,
    },
}

impl std::fmt::Display for Expression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Group(g) => format!("(group {g})"),
            Self::Literal(s) => s.to_string(),
            Self::Unary { operator, right } => format!("({} {})", operator.lexeme, right),
            Self::Binary {
                left,
                operator,
                right,
            } => format!("({} {} {})", operator.lexeme, left, right),
        };
        write!(f, "{name}")
    }
}

#[derive(Debug, PartialEq)]
pub enum Literal {
    Boolean(bool),
    Nil,
    Number(f64),
    String(String),
}

impl std::fmt::Display for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Boolean(b) => write!(f, "{b}"),
            Self::Nil => f.write_str("nil"),
            Self::Number(n) if n.fract() == 0.0 => write!(f, "{n:.1}"),
            Self::Number(n) => write!(f, "{n}"),
            Self::String(s) => f.write_str(s),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_literal_display_integer_number() {
        assert_eq!(Literal::Number(42.0).to_string(), "42.0");
    }

    #[test]
    fn test_literal_display_decimal_number() {
        assert_eq!(Literal::Number(42.5).to_string(), "42.5");
    }
}
