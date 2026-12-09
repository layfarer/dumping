use crate::token::Token;

#[derive(Debug, PartialEq)]
pub enum Expression {
    Assignment {
        identifier: Token,
        expression: Box<Self>,
    },
    Literal(Literal),
    Group(Box<Self>),
    Unary {
        operator: Token,
        right: Box<Self>,
    },
    Binary {
        left: Box<Self>,
        operator: Token,
        right: Box<Self>,
    },
    Variable(Token),
}

impl std::fmt::Display for Expression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Assignment {
                identifier,
                expression,
            } => format!("({} = {})", identifier.lexeme, expression),
            Self::Group(g) => format!("(group {g})"),
            Self::Literal(s) => s.to_string(),
            Self::Unary { operator, right } => format!("({} {})", operator.lexeme, right),
            Self::Binary {
                left,
                operator,
                right,
            } => format!("({} {} {})", operator.lexeme, left, right),
            Self::Variable(var) => var.lexeme.clone(),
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
mod tests;
