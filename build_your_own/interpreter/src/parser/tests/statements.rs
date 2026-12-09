use super::super::*;
use crate::expression::{Expression, Literal};
use crate::test_utils::dummy_token;
use crate::token::TokenLiteral;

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

#[test]
fn test_var_valid_statement_without_expression() {
    let varname = String::from("somevar");
    let tokens = vec![
        dummy_token(TokenType::Reserved(Keyword::Var)),
        Token {
            ttype: TokenType::Identifier,
            lexeme: varname.clone(),
            literal: TokenLiteral::Null,
            line: 1,
        },
        dummy_token(TokenType::Semicolon),
        Token::eof(),
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.statement();
    assert_eq!(
        result,
        Ok(Statement::Var(varname, Expression::Literal(Literal::Nil)))
    );
    assert_eq!(parser.index, 3);
}

#[test]
fn test_block_valid_statements() {
    let tokens = vec![
        dummy_token(TokenType::LBrace),
        dummy_token(TokenType::Reserved(Keyword::True)),
        dummy_token(TokenType::Semicolon),
        dummy_token(TokenType::Reserved(Keyword::False)),
        dummy_token(TokenType::Semicolon),
        dummy_token(TokenType::RBrace),
        Token::eof(),
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.statement();
    assert_eq!(
        result,
        Ok(Statement::Block(vec![
            Statement::Expression(Expression::Literal(Literal::Boolean(true))),
            Statement::Expression(Expression::Literal(Literal::Boolean(false)))
        ]))
    );
    assert_eq!(parser.index, 6);
}

#[test]
fn test_block_invalid_statements() {
    let tokens = vec![
        dummy_token(TokenType::LBrace),
        dummy_token(TokenType::Reserved(Keyword::True)),
        dummy_token(TokenType::Semicolon),
        dummy_token(TokenType::Reserved(Keyword::False)),
        dummy_token(TokenType::RBrace),
        Token::eof(),
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.statement();
    assert_eq!(
        result,
        Err(ParserError {
            message: String::from("Invalid statement"),
            token: dummy_token(TokenType::RBrace)
        })
    );
    assert_eq!(parser.index, 4);
}

#[test]
fn test_block_missing_closing_bracket() {
    let tokens = vec![
        dummy_token(TokenType::LBrace),
        dummy_token(TokenType::Reserved(Keyword::True)),
        dummy_token(TokenType::Semicolon),
        dummy_token(TokenType::Reserved(Keyword::False)),
        dummy_token(TokenType::Semicolon),
        Token::eof(),
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.statement();
    assert_eq!(
        result,
        Err(ParserError {
            message: String::from("Invalid statement"),
            token: Token::eof()
        })
    );
    assert_eq!(parser.index, 5);
}
