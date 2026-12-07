use std::fmt;

use crate::lexer::token::{Keyword, Token, TokenLiteral, TokenType};

pub struct Parser {
    tokens: Vec<Token>,
    index: usize,
}

impl Parser {
    pub fn new(mut tokens: Vec<Token>) -> Self {
        if tokens.last().is_none_or(|t| t.ttype != TokenType::Eof) {
            tokens.push(Token {
                ttype: TokenType::Eof,
                lexeme: "".to_string(),
                literal: TokenLiteral::Null,
                line: 1,
            });
        }

        Self { tokens, index: 0 }
    }

    pub fn expression(&mut self) -> Option<Expression> {
        self.equality()
    }

    fn equality(&mut self) -> Option<Expression> {
        self.binary(
            &[TokenType::BangEqual, TokenType::EqualEqual],
            Self::comparison,
        )
    }

    fn comparison(&mut self) -> Option<Expression> {
        self.binary(
            &[
                TokenType::Greater,
                TokenType::GreaterEqual,
                TokenType::Less,
                TokenType::LessEqual,
            ],
            Self::term,
        )
    }

    fn term(&mut self) -> Option<Expression> {
        self.binary(&[TokenType::Plus, TokenType::Minus], Self::factor)
    }

    fn factor(&mut self) -> Option<Expression> {
        self.binary(&[TokenType::Slash, TokenType::Star], Self::unary)
    }

    fn unary(&mut self) -> Option<Expression> {
        if let Some(tok) = self.match_current(&[TokenType::Bang, TokenType::Minus]) {
            return Some(Expression::Unary {
                operator: tok.clone(),
                right: Box::new(self.unary()?),
            });
        }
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
            (TokenType::LParen, _) => {
                self.consume();
                let group = self.expression()?;
                self.check_current(&TokenType::RParen)?;
                Expression::Group(Box::new(group))
            }
            _ => {
                eprintln!("Invalid token {c}");
                return None;
            }
        };

        self.index += 1;
        Some(result)
    }

    fn binary(
        &mut self,
        operators: &[TokenType],
        next: fn(&mut Self) -> Option<Expression>,
    ) -> Option<Expression> {
        let mut expression = next(self)?;

        while let Some(t) = self.match_current(operators) {
            let operator = t.clone();
            let right = next(self)?;

            expression = Expression::Binary {
                left: Box::new(expression),
                operator,
                right: Box::new(right),
            };
        }

        Some(expression)
    }

    fn current_token(&self) -> Option<&Token> {
        self.tokens.get(self.index)
    }

    fn consume(&mut self) -> Option<&Token> {
        let previous = self.index;
        self.current_token()
            .is_some_and(|t| t.ttype != TokenType::Eof)
            .then(|| self.index += 1);
        self.tokens.get(previous)
    }

    fn match_current(&mut self, token_types: &[TokenType]) -> Option<&Token> {
        token_types
            .iter()
            .any(|ttype| self.check_current(ttype).is_some())
            .then(|| self.consume())
            .flatten()
    }

    fn check_current(&self, token_type: &TokenType) -> Option<&Token> {
        self.current_token()
            .filter(|t| t.ttype != TokenType::Eof && t.ttype == *token_type)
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
}

impl fmt::Display for Expression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::token::TokenLiteral;

    fn dummy_token(ttype: TokenType) -> Token {
        Token {
            ttype,
            lexeme: String::new(),
            literal: TokenLiteral::Null,
            line: 1,
        }
    }

    #[test]
    fn test_current_token() {
        let tokens = vec![dummy_token(TokenType::Identifier)];
        let parser = Parser::new(tokens);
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
        let mut parser = Parser::new(tokens);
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
        let mut parser = Parser::new(tokens);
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
        let mut parser = Parser::new(tokens);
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
        let mut parser = Parser::new(tokens);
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
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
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
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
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
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(
            result,
            Some(Expression::Literal(Literal::String(
                "sample test".to_string()
            )))
        );
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_consume() {
        let tokens = vec![
            dummy_token(TokenType::Identifier),
            dummy_token(TokenType::Plus),
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let previous = parser.consume();
        assert_eq!(previous, Some(&dummy_token(TokenType::Identifier)));
        assert_eq!(parser.current_token(), Some(&dummy_token(TokenType::Plus)));
    }

    #[test]
    fn test_consume_end() {
        let tokens = vec![dummy_token(TokenType::Eof)];
        let mut parser = Parser::new(tokens);
        parser.consume();
        let previous = parser.consume();
        assert_eq!(previous, Some(&dummy_token(TokenType::Eof)));
        assert_eq!(parser.current_token(), Some(&dummy_token(TokenType::Eof)));
    }

    #[test]
    fn test_consume_empty() {
        let mut parser = Parser::new(Vec::new());
        let previous = parser.consume();
        assert_eq!(
            previous,
            Some(&Token {
                ttype: TokenType::Eof,
                lexeme: "".to_string(),
                literal: TokenLiteral::Null,
                line: 1,
            })
        );
        assert_eq!(
            parser.current_token(),
            Some(&Token {
                ttype: TokenType::Eof,
                lexeme: "".to_string(),
                literal: TokenLiteral::Null,
                line: 1,
            })
        )
    }

    #[test]
    fn test_check_current_true() {
        let tokens = vec![dummy_token(TokenType::Plus)];
        let parser = Parser::new(tokens);
        assert_eq!(
            parser.check_current(&TokenType::Plus),
            Some(&dummy_token(TokenType::Plus))
        );
        assert_eq!(parser.index, 0);
    }

    #[test]
    fn test_check_current_false() {
        let tokens = vec![dummy_token(TokenType::Plus)];
        let parser = Parser::new(tokens);
        assert!(parser.check_current(&TokenType::Number).is_none());
        assert_eq!(parser.index, 0);
    }

    #[test]
    fn test_check_current_end() {
        let tokens = vec![dummy_token(TokenType::Eof)];
        let parser = Parser::new(tokens);
        assert!(parser.check_current(&TokenType::Eof).is_none());
        assert_eq!(parser.index, 0);
    }

    #[test]
    fn test_primary_group() {
        let tokens = vec![
            dummy_token(TokenType::LParen),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.4),
                line: 1,
            },
            dummy_token(TokenType::RParen),
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(
            result,
            Some(Expression::Group(Box::new(Expression::Literal(
                Literal::Number(123.4)
            ))))
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_match_current_true() {
        let tokens = vec![
            dummy_token(TokenType::Number),
            dummy_token(TokenType::Identifier),
        ];
        let mut parser = Parser::new(tokens);
        let matches = parser.match_current(&[TokenType::Number, TokenType::Plus]);
        assert_eq!(matches, Some(&dummy_token(TokenType::Number)));
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_match_current_false() {
        let tokens = vec![dummy_token(TokenType::Number), dummy_token(TokenType::Eof)];
        let mut parser = Parser::new(tokens);
        let matches = parser.match_current(&[TokenType::Plus]);
        assert!(matches.is_none());
        assert_eq!(parser.index, 0);
    }

    #[test]
    fn test_unary_minus() {
        let tokens = vec![
            dummy_token(TokenType::Minus),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.4),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.unary();
        assert_eq!(
            result,
            Some(Expression::Unary {
                operator: dummy_token(TokenType::Minus),
                right: Box::new(Expression::Literal(Literal::Number(123.4)))
            })
        );
        assert_eq!(parser.index, 2);
    }

    #[test]
    fn test_unary_bang() {
        let tokens = vec![
            dummy_token(TokenType::Bang),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.4),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.unary();

        assert_eq!(
            result,
            Some(Expression::Unary {
                operator: dummy_token(TokenType::Bang),
                right: Box::new(Expression::Literal(Literal::Number(123.4)))
            })
        );
        assert_eq!(parser.index, 2);
    }

    #[test]
    fn test_unary_double_bang() {
        let tokens = vec![
            dummy_token(TokenType::Bang),
            dummy_token(TokenType::Bang),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.4),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.unary();
        assert_eq!(
            result,
            Some(Expression::Unary {
                operator: dummy_token(TokenType::Bang),
                right: Box::new(Expression::Unary {
                    operator: dummy_token(TokenType::Bang),
                    right: Box::new(Expression::Literal(Literal::Number(123.4)))
                })
            })
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_primary_group_can_contain_unary() {
        let tokens = vec![
            dummy_token(TokenType::LParen),
            dummy_token(TokenType::Bang),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.4),
                line: 1,
            },
            dummy_token(TokenType::RParen),
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(
            result,
            Some(Expression::Group(Box::new(Expression::Unary {
                operator: dummy_token(TokenType::Bang),
                right: Box::new(Expression::Literal(Literal::Number(123.4)))
            }))),
        );
        assert_eq!(parser.index, 4);
    }

    #[test]
    fn test_factor_slash() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::Slash),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.factor();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Literal(Literal::Number(123.0))),
                operator: dummy_token(TokenType::Slash),
                right: Box::new(Expression::Literal(Literal::Number(456.0))),
            })
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_factor_star() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::Star),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.factor();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Literal(Literal::Number(123.0))),
                operator: dummy_token(TokenType::Star),
                right: Box::new(Expression::Literal(Literal::Number(456.0))),
            })
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_factor_chain() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::Star),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Slash),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(789.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.factor();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Binary {
                    left: Box::new(Expression::Literal(Literal::Number(123.0))),
                    operator: dummy_token(TokenType::Star),
                    right: Box::new(Expression::Literal(Literal::Number(456.0))),
                }),
                operator: dummy_token(TokenType::Slash),
                right: Box::new(Expression::Literal(Literal::Number(789.0))),
            })
        );
        assert_eq!(parser.index, 5);
    }

    #[test]
    fn test_term_plus() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::Plus),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.term();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Literal(Literal::Number(123.0))),
                operator: dummy_token(TokenType::Plus),
                right: Box::new(Expression::Literal(Literal::Number(456.0))),
            })
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_term_minus() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::Minus),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.term();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Literal(Literal::Number(123.0))),
                operator: dummy_token(TokenType::Minus),
                right: Box::new(Expression::Literal(Literal::Number(456.0))),
            })
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_term_chain() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::Minus),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Plus),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(789.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.term();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Binary {
                    left: Box::new(Expression::Literal(Literal::Number(123.0))),
                    operator: dummy_token(TokenType::Minus),
                    right: Box::new(Expression::Literal(Literal::Number(456.0))),
                }),
                operator: dummy_token(TokenType::Plus),
                right: Box::new(Expression::Literal(Literal::Number(789.0))),
            })
        );
        assert_eq!(parser.index, 5);
    }

    #[test]
    fn test_comparison_less() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::Less),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.comparison();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Literal(Literal::Number(123.0))),
                operator: dummy_token(TokenType::Less),
                right: Box::new(Expression::Literal(Literal::Number(456.0))),
            })
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_comparison_less_equal() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::LessEqual),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.comparison();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Literal(Literal::Number(123.0))),
                operator: dummy_token(TokenType::LessEqual),
                right: Box::new(Expression::Literal(Literal::Number(456.0))),
            })
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_comparison_greater() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::Greater),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.comparison();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Literal(Literal::Number(123.0))),
                operator: dummy_token(TokenType::Greater),
                right: Box::new(Expression::Literal(Literal::Number(456.0))),
            })
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_comparison_greater_equal() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::GreaterEqual),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.comparison();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Literal(Literal::Number(123.0))),
                operator: dummy_token(TokenType::GreaterEqual),
                right: Box::new(Expression::Literal(Literal::Number(456.0))),
            })
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_comparison_chain() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::Less),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::GreaterEqual),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(789.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.comparison();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Binary {
                    left: Box::new(Expression::Literal(Literal::Number(123.0))),
                    operator: dummy_token(TokenType::Less),
                    right: Box::new(Expression::Literal(Literal::Number(456.0))),
                }),
                operator: dummy_token(TokenType::GreaterEqual),
                right: Box::new(Expression::Literal(Literal::Number(789.0))),
            })
        );
        assert_eq!(parser.index, 5);
    }

    #[test]
    fn test_equality_bang_equal() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::BangEqual),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.equality();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Literal(Literal::Number(123.0))),
                operator: dummy_token(TokenType::BangEqual),
                right: Box::new(Expression::Literal(Literal::Number(456.0))),
            })
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_equality_equal_equal() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::EqualEqual),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.equality();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Literal(Literal::Number(123.0))),
                operator: dummy_token(TokenType::EqualEqual),
                right: Box::new(Expression::Literal(Literal::Number(456.0))),
            })
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_equality_chain() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            dummy_token(TokenType::BangEqual),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(456.0),
                line: 1,
            },
            dummy_token(TokenType::EqualEqual),
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(789.0),
                line: 1,
            },
            dummy_token(TokenType::Eof),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.equality();
        assert_eq!(
            result,
            Some(Expression::Binary {
                left: Box::new(Expression::Binary {
                    left: Box::new(Expression::Literal(Literal::Number(123.0))),
                    operator: dummy_token(TokenType::BangEqual),
                    right: Box::new(Expression::Literal(Literal::Number(456.0))),
                }),
                operator: dummy_token(TokenType::EqualEqual),
                right: Box::new(Expression::Literal(Literal::Number(789.0))),
            })
        );
        assert_eq!(parser.index, 5);
    }

    #[test]
    fn test_parser_new_last_token_is_eof() {
        let tokens = vec![
            Token {
                ttype: TokenType::Number,
                lexeme: String::new(),
                literal: TokenLiteral::Number(123.0),
                line: 1,
            },
            Token {
                ttype: TokenType::Eof,
                lexeme: "".to_string(),
                literal: TokenLiteral::Null,
                line: 1,
            },
        ];
        let mut parser = Parser::new(tokens);
        parser.consume();
        assert_eq!(
            parser.current_token(),
            Some(&Token {
                ttype: TokenType::Eof,
                lexeme: String::from(""),
                literal: TokenLiteral::Null,
                line: 1,
            })
        );
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_parser_new_last_token_is_not_eof() {
        let tokens = vec![Token {
            ttype: TokenType::Number,
            lexeme: String::new(),
            literal: TokenLiteral::Number(123.0),
            line: 1,
        }];
        let mut parser = Parser::new(tokens);
        parser.consume();
        assert_eq!(
            parser.current_token(),
            Some(&Token {
                ttype: TokenType::Eof,
                lexeme: String::from(""),
                literal: TokenLiteral::Null,
                line: 1,
            })
        );
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_parser_new_no_tokens() {
        let tokens = Vec::new();
        let mut parser = Parser::new(tokens);
        parser.consume();
        assert_eq!(
            parser.current_token(),
            Some(&Token {
                ttype: TokenType::Eof,
                lexeme: String::from(""),
                literal: TokenLiteral::Null,
                line: 1,
            })
        );
        assert_eq!(parser.index, 0);
    }
}

