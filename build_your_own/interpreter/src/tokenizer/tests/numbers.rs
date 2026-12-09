use super::super::*;

#[test]
fn test_number_no_current_character() {
    let mut t = Tokenizer {
        iter: "123".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    assert!(t.number().is_none())
}

#[test]
fn test_number_no_digit() {
    let mut t = Tokenizer {
        iter: "abcxyz".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert!(t.number().is_none())
}

#[test]
fn test_number_single_digit() {
    let mut t = Tokenizer {
        iter: "4".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert_eq!(
        t.number(),
        Some(Ok(Token {
            ttype: TokenType::Number,
            lexeme: "4".to_string(),
            literal: TokenLiteral::Number(4.0),
            line: 1,
        }))
    )
}

#[test]
fn test_number_multiple_digits_without_dot() {
    let mut t = Tokenizer {
        iter: "4242".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert_eq!(
        t.number(),
        Some(Ok(Token {
            ttype: TokenType::Number,
            lexeme: "4242".to_string(),
            literal: TokenLiteral::Number(4242.0),
            line: 1,
        }))
    )
}

#[test]
fn test_number_multiple_digits_with_dot_without_decimals() {
    let mut t = Tokenizer {
        iter: "4242.characters".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert_eq!(
        t.number(),
        Some(Ok(Token {
            ttype: TokenType::Number,
            lexeme: "4242".to_string(),
            literal: TokenLiteral::Number(4242.0),
            line: 1,
        }))
    )
}

#[test]
fn test_number_multiple_digits_with_dot_and_decimals() {
    let mut t = Tokenizer {
        iter: "4242.42".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert_eq!(
        t.number(),
        Some(Ok(Token {
            ttype: TokenType::Number,
            lexeme: "4242.42".to_string(),
            literal: TokenLiteral::Number(4242.42),
            line: 1,
        }))
    )
}

#[test]
fn test_number_multiple_dots() {
    let mut t = Tokenizer {
        iter: "1.2.3".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    assert_eq!(
        t.number(),
        Some(Ok(Token {
            ttype: TokenType::Number,
            lexeme: "1.2".to_string(),
            literal: TokenLiteral::Number(1.2),
            line: 1,
        }))
    )
}
