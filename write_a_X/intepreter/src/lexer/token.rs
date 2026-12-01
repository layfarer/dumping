use std::collections::HashMap;
use std::fmt;

pub type TokenResult = Result<Token, TokenError>;

pub const SINGLE_CHARACTER_LEXEMES: &[(&str, TokenType)] = &[
    (",", TokenType::Comma),
    (".", TokenType::Dot),
    ("{", TokenType::LBrace),
    ("}", TokenType::RBrace),
    ("(", TokenType::LParen),
    (")", TokenType::RParen),
    ("-", TokenType::Minus),
    ("+", TokenType::Plus),
    (";", TokenType::Semicolon),
    ("*", TokenType::Star),
];

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Comma,
    Dot,
    LBrace,
    LParen,
    Minus,
    Plus,
    RBrace,
    RParen,
    Semicolon,
    Star,
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use TokenType::*;
        let name = match self {
            Comma => "COMMA",
            Dot => "DOT",
            LBrace => "LEFT_BRACE",
            LParen => "LEFT_PAREN",
            Minus => "MINUS",
            Plus => "PLUS",
            RBrace => "RIGHT_BRACE",
            RParen => "RIGHT_PAREN",
            Semicolon => "SEMICOLON",
            Star => "STAR",
        };
        write!(f, "{name}")
    }
}

#[derive(Debug, PartialEq)]
pub struct Token {
    pub ttype: TokenType,
    pub lexeme: String,
    pub literal: String,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.ttype, self.lexeme, self.literal)
    }
}

#[derive(Debug, PartialEq)]
pub struct TokenError {
    pub message: String,
}

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[line 1] error: {}", self.message)
    }
}

pub fn build_lexemes_map(list: &[(&str, TokenType)]) -> HashMap<String, TokenType> {
    HashMap::from_iter(list.iter().map(|n| (n.0.to_owned(), n.1.clone())))
}
