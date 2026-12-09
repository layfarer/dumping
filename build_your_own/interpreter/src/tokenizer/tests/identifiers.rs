use super::super::*;

#[test]
fn test_identifier_no_current_character() {
    let mut t = Tokenizer {
        iter: "foo".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    assert!(t.identifier().is_none());
}

#[test]
fn test_identifier_no_letter_or_underscore() {
    let mut t = Tokenizer {
        iter: "(".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert!(t.identifier().is_none());
}

#[test]
fn test_identifier_all_letters() {
    let mut t = Tokenizer {
        iter: "foo".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert_eq!(
        t.identifier(),
        Some(Ok(Token {
            ttype: TokenType::Identifier,
            lexeme: "foo".to_string(),
            literal: TokenLiteral::Null,
            line: 1,
        }))
    )
}

#[test]
fn test_identifier_start_with_underscore() {
    let mut t = Tokenizer {
        iter: "_foo".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert_eq!(
        t.identifier(),
        Some(Ok(Token {
            ttype: TokenType::Identifier,
            lexeme: "_foo".to_string(),
            literal: TokenLiteral::Null,
            line: 1,
        }))
    )
}

#[test]
fn test_identifier_can_contain_digits() {
    let mut t = Tokenizer {
        iter: "foo8".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert_eq!(
        t.identifier(),
        Some(Ok(Token {
            ttype: TokenType::Identifier,
            lexeme: "foo8".to_string(),
            literal: TokenLiteral::Null,
            line: 1,
        }))
    )
}

#[test]
fn test_identifier_reserved_word() {
    let mut t = Tokenizer {
        iter: "while".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert_eq!(
        t.identifier(),
        Some(Ok(Token {
            ttype: TokenType::Reserved(Keyword::While),
            lexeme: Keyword::While.lexeme(),
            literal: TokenLiteral::Null,
            line: 1,
        }))
    )
}
