use std::collections::HashMap;
use std::fmt;

pub type TokenResult = Result<Token, TokenError>;

pub const SINGLE_CHARACTER_LEXEMES: &[(&str, TokenType)] = &[
    (",", TokenType::Comma),
    (".", TokenType::Dot),
    (";", TokenType::Semicolon),
    ("/", TokenType::Slash),
    ("\n", TokenType::Newline),
    (" ", TokenType::Whitespace),
    ("\t", TokenType::Whitespace),
    ("!", TokenType::Bang),
    ("=", TokenType::Equal),
    (">", TokenType::Greater),
    ("<", TokenType::Less),
    ("{", TokenType::LBrace),
    ("}", TokenType::RBrace),
    ("(", TokenType::LParen),
    (")", TokenType::RParen),
    ("+", TokenType::Plus),
    ("-", TokenType::Minus),
    ("*", TokenType::Star),
];

pub const MULTI_CHARACTER_LEXEMES: &[(&str, TokenType)] = &[
    ("//", TokenType::Comment),
    ("==", TokenType::EqualEqual),
    ("!=", TokenType::BangEqual),
    (">=", TokenType::GreaterEqual),
    ("<=", TokenType::LessEqual),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenType {
    Comma,
    Dot,
    Semicolon,
    Slash,
    Newline,
    Whitespace,

    Bang,

    Equal,
    EqualEqual,
    BangEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    LBrace,
    RBrace,
    LParen,
    RParen,

    Plus,
    Minus,
    Star,

    Comment,
    String,
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use TokenType::*;
        let name = match self {
            Comma => "COMMA",
            Dot => "DOT",
            Semicolon => "SEMICOLON",
            Slash => "SLASH",
            Newline => "NEWLINE",
            Whitespace => "WHITESPACE",

            Bang => "BANG",

            Equal => "EQUAL",
            EqualEqual => "EQUAL_EQUAL",
            BangEqual => "BANG_EQUAL",
            Greater => "GREATER",
            GreaterEqual => "GREATER_EQUAL",
            Less => "LESS",
            LessEqual => "LESS_EQUAL",

            LBrace => "LEFT_BRACE",
            RBrace => "RIGHT_BRACE",
            LParen => "LEFT_PAREN",
            RParen => "RIGHT_PAREN",

            Plus => "PLUS",
            Minus => "MINUS",
            Star => "STAR",

            Comment => "COMMENT",
            String => "STRING",
        };
        write!(f, "{name}")
    }
}

#[derive(Debug, PartialEq, Eq)]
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

#[derive(Debug, PartialEq, Eq)]
pub struct TokenError {
    pub message: String,
    pub line: u16,
}

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[line {}] error: {}", self.line, self.message)
    }
}

pub fn build_lexemes_map(list: &[(&str, TokenType)]) -> HashMap<String, TokenType> {
    HashMap::from_iter(list.iter().map(|n| (n.0.to_owned(), n.1.clone())))
}
