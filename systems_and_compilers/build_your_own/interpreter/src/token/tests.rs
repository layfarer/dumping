use super::*;

#[test]
fn test_token_literal_number_integer() {
    let literal = TokenLiteral::Number(42.0);
    assert_eq!(literal.to_string(), "42.0");
}

#[test]
fn test_token_literal_number_float() {
    let literal = TokenLiteral::Number(42.42);
    assert_eq!(literal.to_string(), "42.42");
}

#[test]
fn test_keyword_from_str_valid() {
    assert_eq!("while".parse::<Keyword>(), Ok(Keyword::While));
}

#[test]
fn test_keyword_from_str_unknown() {
    assert_eq!("foo".parse::<Keyword>(), Err(()));
}

#[test]
fn test_keyword_from_str_case_sensitive() {
    assert_eq!("WHILE".parse::<Keyword>(), Err(()));
}

#[test]
fn test_keyword_from_str_empty() {
    assert_eq!("".parse::<Keyword>(), Err(()));
}

#[test]
fn test_keyword_as_str() {
    assert_eq!(Keyword::While.as_str(), "while");
}

#[test]
fn test_eof() {
    assert_eq!(
        Token::eof(),
        Token {
            ttype: TokenType::Eof,
            lexeme: String::new(),
            literal: TokenLiteral::Null,
            line: 1
        }
    )
}
