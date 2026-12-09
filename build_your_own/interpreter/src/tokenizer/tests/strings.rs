use super::super::*;
use crate::token::build_lexemes_map;

#[test]
fn test_string_no_current_character() {
    let mut t = Tokenizer {
        iter: "characters".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    assert!(t.string().is_none());
}

#[test]
fn test_string_no_double_quotes() {
    let mut t = Tokenizer {
        iter: "characters".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };

    t.advance();
    assert!(t.string().is_none());
}

#[test]
fn test_string_valid_string() {
    let mut t = Tokenizer {
        iter: "\"Some string\"".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: build_lexemes_map(&[("==", TokenType::EqualEqual)]),
    };
    t.advance();
    assert_eq!(
        t.string(),
        Some(Ok(Token {
            ttype: TokenType::String,
            lexeme: "\"Some string\"".to_string(),
            literal: TokenLiteral::String("Some string".to_string()),
            line: 1,
        }))
    )
}

#[test]
fn test_string_unterminated() {
    let mut t = Tokenizer {
        iter: "\"Some string".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert_eq!(
        t.string(),
        Some(Err(TokenError {
            message: "Unterminated string".to_string(),
            line: 1,
        }))
    )
}
