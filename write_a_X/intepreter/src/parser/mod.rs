use std::fmt;

use crate::lexer::token::{Keyword, Token, TokenLiteral, TokenType};

pub struct Parser {
    pub tokens: Vec<Token>,
    pub index: usize,
}

impl Parser {
    pub fn expression(&mut self) -> Option<Expression> {
        self.primary()
    }

    fn primary(&mut self) -> Option<Expression> {
        let c = self.current_token()?;

        let result = match (&c.ttype, &c.literal) {
            (TokenType::Number, TokenLiteral::Number(n)) => {
                Expression::Literal(Literal::Number(*n))
            }
            (TokenType::Reserved(s), _) => match s {
                Keyword::True => Expression::Literal(Literal::Boolean(true)),
                Keyword::False => Expression::Literal(Literal::Boolean(false)),
                Keyword::Nil => Expression::Literal(Literal::Nil),
                _ => return None,
            },
            (TokenType::String, TokenLiteral::String(s)) => {
                Expression::Literal(Literal::String(s.to_string()))
            }
            _ => {
                eprintln!("Invalid token {c}");
                return None;
            }
        };

        self.index += 1;
        Some(result)
    }

    fn current_token(&self) -> Option<&Token> {
        self.tokens.get(self.index)
    }
}

#[derive(Debug, PartialEq)]
pub enum Literal {
    Boolean(bool),
    Nil,
    Number(f64),
    String(String),
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Boolean(b) => write!(f, "{b}"),
            Self::Nil => f.write_str("nil"),
            Self::Number(n) if n.fract() == 0.0 => write!(f, "{n:.1}"),
            Self::Number(n) => write!(f, "{n}"),
            Self::String(s) => f.write_str(s),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Expression {
    Literal(Literal),
}

impl fmt::Display for Expression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Literal(s) => s.to_string(),
        };
        write!(f, "{name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::token::TokenLiteral;

    fn dummy_token(ttype: TokenType) -> Token {
        Token {
            ttype,
            lexeme: String::new(),
            literal: TokenLiteral::Null,
        }
    }

    #[test]
    fn test_current_token() {
        let tokens = vec![dummy_token(TokenType::Identifier)];
        let parser = Parser { tokens, index: 0 };
        assert_eq!(
            parser.current_token(),
            Some(&dummy_token(TokenType::Identifier))
        );
    }

    #[test]
    fn test_primary_true() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::True)),
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser { tokens, index: 0 };
        let result = parser.primary();
        assert_eq!(result, Some(Expression::Literal(Literal::Boolean(true))));
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_primary_false() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::False)),
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser { tokens, index: 0 };
        let result = parser.primary();
        assert_eq!(result, Some(Expression::Literal(Literal::Boolean(false))));
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_primary_nil() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::Nil)),
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser { tokens, index: 0 };
        let result = parser.primary();
        assert_eq!(result, Some(Expression::Literal(Literal::Nil)));
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_primary_unknown_reserved() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::Class)),
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser { tokens, index: 0 };
        let result = parser.primary();
        assert!(result.is_none());
        assert_eq!(parser.index, 0);
    }

    #[test]
    fn test_primary_number_integer() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser { tokens, index: 0 };
        let result = parser.primary();
        assert_eq!(result, Some(Expression::Literal(Literal::Number(123.0))));
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_primary_number_float() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.45),
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser { tokens, index: 0 };
        let result = parser.primary();
        assert_eq!(result, Some(Expression::Literal(Literal::Number(123.45))));
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_literal_display_integer_number() {
        assert_eq!(Literal::Number(42.0).to_string(), "42.0");
    }

    #[test]
    fn test_literal_display_decimal_number() {
        assert_eq!(Literal::Number(42.5).to_string(), "42.5");
    }

    #[test]
    fn test_primary_string() {
        let tokens = vec![
            Token {
                ttype: TokenType::String,
                lexeme: String::new(),
                literal: TokenLiteral::String("sample test".to_string()),
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser { tokens, index: 0 };
        let result = parser.primary();
        assert_eq!(
            result,
            Some(Expression::Literal(Literal::String(
                "sample test".to_string()
            )))
        );
        assert_eq!(parser.index, 1);
    }
}
