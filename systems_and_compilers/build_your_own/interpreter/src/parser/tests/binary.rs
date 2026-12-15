use super::super::*;
use crate::expression::{Expression, Literal};
use crate::test_utils::dummy_token;
use crate::token::TokenLiteral;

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
