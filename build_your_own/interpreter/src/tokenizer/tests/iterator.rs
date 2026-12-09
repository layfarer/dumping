use super::super::*;
use crate::token::build_lexemes_map;

#[test]
fn test_valid_characters() {
    const LEXEMES: &[(&str, TokenType)] = &[
        (",", TokenType::Comma),
        ("(", TokenType::LParen),
        ("+", TokenType::Plus),
    ];

    let mut t = Tokenizer {
        iter: ",(+".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: build_lexemes_map(LEXEMES),
        mc_lexemes: HashMap::new(),
    };
    t.advance();
    let result: Vec<TokenResult> = t.collect();
    assert_eq!(
        result,
        [
            Ok(Token {
                ttype: TokenType::Comma,
                lexeme: ",".to_string(),
                literal: TokenLiteral::Null,
                line: 1,
            }),
            Ok(Token {
                ttype: TokenType::LParen,
                lexeme: "(".to_string(),
                literal: TokenLiteral::Null,
                line: 1,
            }),
            Ok(Token {
                ttype: TokenType::Plus,
                lexeme: "+".to_string(),
                literal: TokenLiteral::Null,
                line: 1,
            }),
        ]
    );
}

#[test]
fn test_invalid_characters() {
    const LEXEMES: &[(&str, TokenType)] = &[
        (",", TokenType::Comma),
        ("(", TokenType::LParen),
        ("+", TokenType::Plus),
    ];

    let mut t = Tokenizer {
        iter: ",@+".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: build_lexemes_map(LEXEMES),
        mc_lexemes: HashMap::new(),
    };
    t.advance();

    let mut result: Vec<TokenResult> = Vec::new();
    for token in &mut t {
        result.push(token);
    }

    assert_eq!(
        result,
        [
            Ok(Token {
                ttype: TokenType::Comma,
                lexeme: ",".to_string(),
                literal: TokenLiteral::Null,
                line: 1,
            }),
            Err(TokenError {
                message: "Unexpected character: @".to_string(),
                line: 1,
            }),
            Ok(Token {
                ttype: TokenType::Plus,
                lexeme: "+".to_string(),
                literal: TokenLiteral::Null,
                line: 1,
            }),
        ]
    );
    assert!(t.errors);
}

#[test]
fn test_empty_input() {
    let mut t = Tokenizer {
        iter: "".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: build_lexemes_map(&[]),
        mc_lexemes: HashMap::new(),
    };
    t.advance();

    let result: Vec<TokenResult> = t.collect();
    assert_eq!(result, []);
}

#[test]
fn test_comment() {
    const SINGLE_LEXEMES: &[(&str, TokenType)] = &[("/", TokenType::Slash)];
    const MULTI_LEXEMES: &[(&str, TokenType)] = &[("//", TokenType::Comment)];

    let mut t = Tokenizer {
        iter: "// Comment".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: build_lexemes_map(SINGLE_LEXEMES),
        mc_lexemes: build_lexemes_map(MULTI_LEXEMES),
    };
    t.advance();

    let mut result = Vec::new();
    for tok in &mut t {
        result.push(tok);
    }

    assert_eq!(
        result,
        [Ok(Token {
            ttype: TokenType::Comment,
            lexeme: "//".to_string(),
            literal: TokenLiteral::Null,
            line: 1,
        })]
    );
    assert_eq!(t.current_line, 2);
}

#[test]
fn test_newline() {
    const SINGLE_LEXEMES: &[(&str, TokenType)] = &[("\n", TokenType::Newline)];

    let mut t = Tokenizer {
        iter: "\n".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: build_lexemes_map(SINGLE_LEXEMES),
        mc_lexemes: HashMap::new(),
    };
    t.advance();

    let mut result = Vec::new();
    for tok in &mut t {
        result.push(tok);
    }
    assert_eq!(
        result,
        [Ok(Token {
            ttype: TokenType::Newline,
            lexeme: "\n".to_string(),
            literal: TokenLiteral::Null,
            line: 1,
        })]
    );
    assert_eq!(t.current_line, 2);
}

#[test]
fn test_string() {
    let mut t = Tokenizer {
        iter: "\"a string\"".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();

    let mut result = Vec::new();
    for tok in &mut t {
        result.push(tok);
    }

    assert_eq!(
        result,
        [Ok(Token {
            ttype: TokenType::String,
            lexeme: "\"a string\"".to_string(),
            literal: TokenLiteral::String("a string".to_string()),
            line: 1,
        })]
    )
}

#[test]
fn test_number() {
    let mut t = Tokenizer {
        iter: "4242.42".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();

    let mut result = Vec::new();
    for tok in &mut t {
        result.push(tok);
    }

    assert_eq!(
        result,
        [Ok(Token {
            ttype: TokenType::Number,
            lexeme: "4242.42".to_string(),
            literal: TokenLiteral::Number(4242.42),
            line: 1,
        })]
    );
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

    let mut result = Vec::new();
    for tok in &mut t {
        result.push(tok);
    }

    assert_eq!(
        result,
        [
            Ok(Token {
                ttype: TokenType::Number,
                lexeme: "1.2".to_string(),
                literal: TokenLiteral::Number(1.2),
                line: 1,
            }),
            Err(TokenError {
                message: "Unexpected character: .".to_string(),
                line: 1
            }),
            Ok(Token {
                ttype: TokenType::Number,
                lexeme: "3".to_string(),
                literal: TokenLiteral::Number(3.0),
                line: 1,
            }),
        ]
    );
}

#[test]
fn test_identifier() {
    let mut t = Tokenizer {
        iter: "foo".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();

    let mut result = Vec::new();
    for tok in &mut t {
        result.push(tok);
    }
    assert_eq!(
        result,
        [Ok(Token {
            ttype: TokenType::Identifier,
            lexeme: "foo".to_string(),
            literal: TokenLiteral::Null,
            line: 1,
        })]
    );
}

#[test]
fn test_reserved_word() {
    let mut t = Tokenizer {
        iter: "for".chars().peekable(),
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: HashMap::new(),
        mc_lexemes: HashMap::new(),
    };
    t.advance();

    let mut result = Vec::new();
    for tok in &mut t {
        result.push(tok);
    }
    assert_eq!(
        result,
        [Ok(Token {
            ttype: TokenType::Reserved(Keyword::For),
            lexeme: Keyword::For.lexeme(),
            literal: TokenLiteral::Null,
            line: 1,
        })]
    );
}
