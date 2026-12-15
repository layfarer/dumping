use super::super::*;
use crate::expression::{Expression, Literal};
use crate::test_utils::dummy_token;
use crate::token::TokenLiteral;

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
fn test_identifier() {
    let identifier_token = Token {
        ttype: TokenType::Identifier,
        lexeme: "somevar".to_string(),
        literal: TokenLiteral::Null,
        line: 1,
    };
    let tokens = vec![identifier_token.clone(), Token::eof()];
    let mut parser = Parser::new(tokens);
    let result = parser.primary();
    assert_eq!(result, Ok(Expression::Variable(identifier_token)));
    assert_eq!(parser.index, 1);
}
