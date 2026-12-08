use crate::expression::{Expression, Literal};
use crate::statement::Statement;
use crate::token::{Keyword, Token, TokenLiteral, TokenType};

pub type ParserResult<T> = Result<T, ParserError>;

pub struct Parser {
    tokens: Vec<Token>,
    index: usize,
}

impl Parser {
    pub fn new(mut tokens: Vec<Token>) -> Self {
        if tokens.last().is_none_or(|t| t.ttype != TokenType::Eof) {
            tokens.push(Token::eof());
        }

        Self { tokens, index: 0 }
    }

    pub fn parse(&mut self) -> ParserResult<Vec<Statement>> {
        let mut statements = Vec::new();
        while !self.check_eof() {
            statements.push(self.statement()?);
        }
        Ok(statements)
    }

    // ===============================================================
    // statement parsing
    // ===============================================================

    pub fn statement(&mut self) -> ParserResult<Statement> {
        if let Some(print) = self.statement_print()? {
            return Ok(print);
        }
        if let Some(var) = self.statement_var()? {
            return Ok(var);
        }
        self.statement_expression()
    }

    pub fn statement_print(&mut self) -> ParserResult<Option<Statement>> {
        if self
            .match_current(&[TokenType::Reserved(Keyword::Print)])
            .is_none()
        {
            return Ok(None);
        }
        let expression = self.expression()?;
        self.expect(&TokenType::Semicolon, "Invalid statement")?;
        Ok(Some(Statement::Print(expression)))
    }

    pub fn statement_expression(&mut self) -> ParserResult<Statement> {
        let expression = self.expression()?;
        self.expect(&TokenType::Semicolon, "Invalid statement")?;
        Ok(Statement::Expression(expression))
    }

    pub fn statement_var(&mut self) -> ParserResult<Option<Statement>> {
        if self
            .match_current(&[TokenType::Reserved(Keyword::Var)])
            .is_none()
        {
            return Ok(None);
        }
        let identifier = self
            .expect(&TokenType::Identifier, "Invalid statement")?
            .clone();
        self.expect(&TokenType::Equal, "Invalid statement")?;
        let expression = self.expression()?;
        self.expect(&TokenType::Semicolon, "invalid statement")?;

        Ok(Some(Statement::Var(identifier.lexeme, expression)))
    }

    // ===============================================================
    // expression parsing
    // ===============================================================

    pub fn expression(&mut self) -> ParserResult<Expression> {
        self.equality()
    }

    fn equality(&mut self) -> ParserResult<Expression> {
        self.binary(
            &[TokenType::BangEqual, TokenType::EqualEqual],
            Self::comparison,
        )
    }

    fn comparison(&mut self) -> ParserResult<Expression> {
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

    fn term(&mut self) -> ParserResult<Expression> {
        self.binary(&[TokenType::Plus, TokenType::Minus], Self::factor)
    }

    fn factor(&mut self) -> ParserResult<Expression> {
        self.binary(&[TokenType::Slash, TokenType::Star], Self::unary)
    }

    fn unary(&mut self) -> ParserResult<Expression> {
        if let Some(tok) = self.match_current(&[TokenType::Bang, TokenType::Minus]) {
            return Ok(Expression::Unary {
                operator: tok.clone(),
                right: Box::new(self.unary()?),
            });
        }
        self.primary()
    }

    fn primary(&mut self) -> ParserResult<Expression> {
        if self.match_current(&[TokenType::LParen]).is_some() {
            let group = self.expression()?;
            self.expect(&TokenType::RParen, "Missing closing round bracker ')'")?;
            return Ok(Expression::Group(Box::new(group)));
        }
        let c = self.current_token();

        let result = match (&c.ttype, &c.literal) {
            (TokenType::Number, TokenLiteral::Number(n)) => {
                Expression::Literal(Literal::Number(*n))
            }
            (TokenType::Reserved(s), _) => match s {
                Keyword::True => Expression::Literal(Literal::Boolean(true)),
                Keyword::False => Expression::Literal(Literal::Boolean(false)),
                Keyword::Nil => Expression::Literal(Literal::Nil),
                _ => {
                    return Err(ParserError {
                        message: "Invalid primary token".to_string(),
                        token: c.clone(),
                    });
                }
            },
            (TokenType::String, TokenLiteral::String(s)) => {
                Expression::Literal(Literal::String(s.to_string()))
            }
            _ => {
                eprintln!("Invalid token {c}");
                return Err(ParserError {
                    message: "Invalid primary token".to_string(),
                    token: c.clone(),
                });
            }
        };

        self.consume();
        Ok(result)
    }

    fn binary(
        &mut self,
        operators: &[TokenType],
        next: fn(&mut Self) -> ParserResult<Expression>,
    ) -> ParserResult<Expression> {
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

        Ok(expression)
    }

    // ===============================================================
    // helpers
    // ===============================================================

    fn expect(&mut self, token_type: &TokenType, message: &str) -> ParserResult<&Token> {
        if !self.check_current(token_type) {
            return Err(ParserError {
                message: message.to_string(),
                token: self.current_token().clone(),
            });
        }

        Ok(self.consume())
    }

    fn current_token(&self) -> &Token {
        &self.tokens[self.index]
    }

    fn consume(&mut self) -> &Token {
        let previous = self.index;
        self.current_token()
            .ttype
            .ne(&TokenType::Eof)
            .then(|| self.index += 1);
        &self.tokens[previous]
    }

    fn match_current(&mut self, token_types: &[TokenType]) -> Option<&Token> {
        token_types
            .iter()
            .any(|ttype| self.check_current(ttype))
            .then(|| self.consume())
    }

    fn check_current(&self, token_type: &TokenType) -> bool {
        let current_token = self.current_token();
        current_token.ttype != TokenType::Eof && current_token.ttype == *token_type
    }

    fn check_eof(&self) -> bool {
        self.current_token().ttype == TokenType::Eof
    }
}

#[derive(Debug, PartialEq)]
pub struct ParserError {
    pub message: String,
    pub token: Token,
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[line {}] Error: {} - Token: {}",
            self.token.line, self.message, self.token.lexeme
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expression::{Expression, Literal};
    use crate::token::TokenLiteral;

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
        assert_eq!(parser.current_token(), &dummy_token(TokenType::Identifier),);
    }

    #[test]
    fn test_primary_true() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::True)),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(result, Ok(Expression::Literal(Literal::Boolean(true))));
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_primary_false() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::False)),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(result, Ok(Expression::Literal(Literal::Boolean(false))));
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_primary_nil() {
        let tokens = vec![dummy_token(TokenType::Reserved(Keyword::Nil)), Token::eof()];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(result, Ok(Expression::Literal(Literal::Nil)));
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_primary_unknown_reserved() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::Class)),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(
            result,
            Err(ParserError {
                message: "Invalid primary token".to_string(),
                token: dummy_token(TokenType::Reserved(Keyword::Class))
            })
        );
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(result, Ok(Expression::Literal(Literal::Number(123.0))));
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(result, Ok(Expression::Literal(Literal::Number(123.45))));
        assert_eq!(parser.index, 1);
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(
            result,
            Ok(Expression::Literal(Literal::String(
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let previous = parser.consume();
        assert_eq!(previous, &dummy_token(TokenType::Identifier));
        assert_eq!(parser.current_token(), (&dummy_token(TokenType::Plus)));
    }

    #[test]
    fn test_consume_end() {
        let tokens = vec![Token::eof()];
        let mut parser = Parser::new(tokens);
        parser.consume();
        let previous = parser.consume();
        assert_eq!(previous, &Token::eof());
        assert_eq!(parser.current_token(), &Token::eof());
    }

    #[test]
    fn test_consume_empty() {
        let mut parser = Parser::new(Vec::new());
        let previous = parser.consume();
        assert_eq!(previous, &Token::eof());
        assert_eq!(parser.current_token(), &Token::eof());
    }

    #[test]
    fn test_check_current_true() {
        let tokens = vec![dummy_token(TokenType::Plus)];
        let parser = Parser::new(tokens);
        assert!(parser.check_current(&TokenType::Plus),);
        assert_eq!(parser.index, 0);
    }

    #[test]
    fn test_check_current_false() {
        let tokens = vec![dummy_token(TokenType::Plus)];
        let parser = Parser::new(tokens);
        assert!(!parser.check_current(&TokenType::Number));
        assert_eq!(parser.index, 0);
    }

    #[test]
    fn test_check_current_end() {
        let tokens = vec![Token::eof()];
        let parser = Parser::new(tokens);
        assert!(!parser.check_current(&TokenType::Eof));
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(
            result,
            Ok(Expression::Group(Box::new(Expression::Literal(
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
        let tokens = vec![dummy_token(TokenType::Number), Token::eof()];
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.unary();
        assert_eq!(
            result,
            Ok(Expression::Unary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.unary();

        assert_eq!(
            result,
            Ok(Expression::Unary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.unary();
        assert_eq!(
            result,
            Ok(Expression::Unary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.primary();
        assert_eq!(
            result,
            Ok(Expression::Group(Box::new(Expression::Unary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.factor();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.factor();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.factor();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.term();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.term();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.term();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.comparison();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.comparison();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.comparison();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.comparison();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.comparison();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.equality();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.equality();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.equality();
        assert_eq!(
            result,
            Ok(Expression::Binary {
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
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        parser.consume();
        assert_eq!(parser.current_token(), &Token::eof());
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
        assert_eq!(parser.current_token(), &Token::eof());
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_parser_new_no_tokens() {
        let tokens = Vec::new();
        let mut parser = Parser::new(tokens);
        parser.consume();
        assert_eq!(parser.current_token(), &Token::eof());
        assert_eq!(parser.index, 0);
    }

    #[test]
    fn test_print_valid_statement() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::Print)),
            dummy_token(TokenType::Reserved(Keyword::True)),
            dummy_token(TokenType::Semicolon),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.statement();
        assert_eq!(
            result,
            Ok(Statement::Print(Expression::Literal(Literal::Boolean(
                true
            ))))
        );
        assert_eq!(parser.index, 3);
    }

    #[test]
    fn test_print_invalid_expression() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::Print)),
            dummy_token(TokenType::Equal),
            dummy_token(TokenType::Semicolon),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.statement();
        assert_eq!(
            result,
            Err(ParserError {
                message: String::from("Invalid primary token"),
                token: dummy_token(TokenType::Equal)
            })
        );
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_print_missing_semicolon() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::Print)),
            dummy_token(TokenType::Reserved(Keyword::True)),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.statement();
        assert_eq!(
            result,
            Err(ParserError {
                message: String::from("Invalid statement"),
                token: dummy_token(TokenType::Eof)
            })
        );
        assert_eq!(parser.index, 2);
    }

    #[test]
    fn test_check_eof_false() {
        let tokens = vec![dummy_token(TokenType::Plus), Token::eof()];
        let parser = Parser::new(tokens);
        assert!(!parser.check_eof());
        assert_eq!(parser.index, 0);
    }

    #[test]
    fn test_check_eof_true() {
        let tokens = vec![Token::eof()];
        let parser = Parser::new(tokens);
        assert!(parser.check_eof());
        assert_eq!(parser.index, 0);
    }

    #[test]
    fn test_check_eof_empty() {
        let parser = Parser::new(Vec::new());
        assert!(parser.check_eof());
        assert_eq!(parser.index, 0);
    }

    #[test]
    fn test_parse_valid_statements() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::Print)),
            dummy_token(TokenType::Reserved(Keyword::True)),
            dummy_token(TokenType::Semicolon),
            dummy_token(TokenType::Reserved(Keyword::Print)),
            dummy_token(TokenType::Reserved(Keyword::False)),
            dummy_token(TokenType::Semicolon),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.parse();
        assert_eq!(
            result,
            Ok(vec![
                Statement::Print(Expression::Literal(Literal::Boolean(true))),
                Statement::Print(Expression::Literal(Literal::Boolean(false))),
            ])
        );
        assert_eq!(parser.index, 6);
    }

    #[test]
    fn test_parse_invalid_statement() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::Print)),
            dummy_token(TokenType::Reserved(Keyword::True)),
            dummy_token(TokenType::Semicolon),
            dummy_token(TokenType::Reserved(Keyword::Print)),
            dummy_token(TokenType::Reserved(Keyword::False)),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.parse();
        assert_eq!(
            result,
            Err(ParserError {
                message: String::from("Invalid statement"),
                token: dummy_token(TokenType::Eof)
            })
        );
        assert_eq!(parser.index, 5);
    }

    #[test]
    fn test_expression_valid_statement() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::True)),
            dummy_token(TokenType::Semicolon),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.statement();
        assert_eq!(
            result,
            Ok(Statement::Expression(Expression::Literal(
                Literal::Boolean(true)
            )))
        );
        assert_eq!(parser.index, 2);
    }

    #[test]
    fn test_expression_invalid_expression() {
        let tokens = vec![
            dummy_token(TokenType::Equal),
            dummy_token(TokenType::Semicolon),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.statement();
        assert_eq!(
            result,
            Err(ParserError {
                message: String::from("Invalid primary token"),
                token: dummy_token(TokenType::Equal)
            })
        );
    }

    #[test]
    fn test_var_valid_statement_with_expression() {
        let varname = String::from("somevar");
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::Var)),
            Token {
                ttype: TokenType::Identifier,
                lexeme: varname.clone(),
                literal: TokenLiteral::Null,
                line: 1,
            },
            dummy_token(TokenType::Equal),
            dummy_token(TokenType::Reserved(Keyword::True)),
            dummy_token(TokenType::Semicolon),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.statement();
        assert_eq!(
            result,
            Ok(Statement::Var(
                varname,
                Expression::Literal(Literal::Boolean(true))
            ))
        );
        assert_eq!(parser.index, 5);
    }

    #[test]
    fn test_var_missing_identifier() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::Var)),
            dummy_token(TokenType::Equal),
            dummy_token(TokenType::Reserved(Keyword::True)),
            dummy_token(TokenType::Semicolon),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.statement();
        assert_eq!(
            result,
            Err(ParserError {
                message: String::from("Invalid statement"),
                token: dummy_token(TokenType::Equal)
            })
        );
        assert_eq!(parser.index, 1);
    }

    #[test]
    fn test_var_invalid_expression() {
        let tokens = vec![
            dummy_token(TokenType::Reserved(Keyword::Var)),
            Token {
                ttype: TokenType::Identifier,
                lexeme: String::from("varname"),
                literal: TokenLiteral::Null,
                line: 1,
            },
            dummy_token(TokenType::Equal),
            dummy_token(TokenType::Semicolon),
            Token::eof(),
        ];
        let mut parser = Parser::new(tokens);
        let result = parser.statement();
        assert_eq!(
            result,
            Err(ParserError {
                message: String::from("Invalid primary token"),
                token: dummy_token(TokenType::Semicolon)
            })
        );
        assert_eq!(parser.index, 3);
    }
}
