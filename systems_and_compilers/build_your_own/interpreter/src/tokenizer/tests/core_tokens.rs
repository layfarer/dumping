use super::super::*;
use crate::token::build_lexemes_map;

#[test]
fn test_advance() {
    let mut t = Tokenizer {
        iter: "Some string".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };

    t.advance();
    let character = t.advance();
    assert_eq!(t.current_character, Some('o'));
    assert_eq!(character, Some('o'));
}

#[test]
fn test_tokenize_no_current_character() {
    let mut t = Tokenizer {
        iter: "Some string".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    assert!(t.single_character_token().is_none());
}

#[test]
fn test_tokenize_valid_character() {
    let mut t = Tokenizer {
        iter: ",".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: build_lexemes_map(&[(",", TokenType::Comma)]),
        mc_lexemes: HashMap::new(),
    };

    t.advance();
    let token = t.single_character_token();
    assert!(token.is_some_and(|res| res.is_ok_and(|tok| tok
        == Token {
            ttype: TokenType::Comma,
            lexeme: ",".to_string(),
            literal: TokenLiteral::Null,
            line: 1,
        })))
}

#[test]
fn test_tokenize_invalid_character() {
    let mut t = Tokenizer {
        iter: "@".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: build_lexemes_map(&[(",", TokenType::Comma)]),
        mc_lexemes: HashMap::new(),
    };

    t.advance();
    let token = t.single_character_token();
    assert!(token.is_none());
}

#[test]
fn test_multi_character_no_current_character() {
    let mut t = Tokenizer {
        iter: "some string".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    assert!(t.multi_character_token().is_none());
}

#[test]
fn test_multi_character_valid_character() {
    let mut t = Tokenizer {
        iter: "==".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: build_lexemes_map(&[("==", TokenType::EqualEqual)]),
    };
    t.advance();
    let tok = t.multi_character_token();
    assert_eq!(
        tok,
        Some(Ok(Token {
            ttype: TokenType::EqualEqual,
            lexeme: "==".to_string(),
            literal: TokenLiteral::Null,
            line: 1,
        }))
    );
}

#[test]
fn test_multi_character_invalid_character() {
    let mut t = Tokenizer {
        iter: "@".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: build_lexemes_map(&[("==", TokenType::EqualEqual)]),
    };
    t.advance();
    let tok = t.multi_character_token();
    assert!(tok.is_none());
}
