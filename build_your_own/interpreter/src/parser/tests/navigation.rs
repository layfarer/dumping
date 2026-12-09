use super::super::*;
use crate::test_utils::dummy_token;
use crate::token::TokenLiteral;

#[test]
fn test_current_token() {
    let tokens = vec![dummy_token(TokenType::Identifier)];
    let parser = Parser::new(tokens);
    assert_eq!(parser.current_token(), &dummy_token(TokenType::Identifier),);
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
