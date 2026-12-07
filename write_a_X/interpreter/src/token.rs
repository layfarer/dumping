use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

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

pub const KEYWORDS: &[(&str, Keyword)] = &[
    ("and", Keyword::And),
    ("class", Keyword::Class),
    ("else", Keyword::Else),
    ("false", Keyword::False),
    ("for", Keyword::For),
    ("fun", Keyword::Fn),
    ("if", Keyword::If),
    ("nil", Keyword::Nil),
    ("or", Keyword::Or),
    ("print", Keyword::Print),
    ("return", Keyword::Return),
    ("super", Keyword::Super),
    ("this", Keyword::This),
    ("true", Keyword::True),
    ("var", Keyword::Var),
    ("while", Keyword::While),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub literal: TokenLiteral,
    pub lexeme: String,
    pub line: u16,
    pub ttype: TokenType,
}

impl Token {
    pub const fn eof() -> Self {
        Self {
            ttype: TokenType::Eof,
            lexeme: String::new(),
            literal: TokenLiteral::Null,
            line: 1,
        }
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.ttype, self.lexeme, self.literal)
    }
}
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
    Number,
    Identifier,
    Reserved(Keyword),
    Eof,
}

impl TokenType {
    pub const fn is_trivia(&self) -> bool {
        matches!(self, Self::Comment | Self::Newline | Self::Whitespace)
    }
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
            Number => "NUMBER",
            Identifier => "IDENTIFIER",
            Reserved(kw) => &kw.to_string(),
            Eof => "EOF",
        };
        write!(f, "{name}")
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

#[derive(Clone, Debug, PartialEq)]
pub enum TokenLiteral {
    Null,
    Number(f64),
    String(String),
}

impl fmt::Display for TokenLiteral {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => write!(f, "null"),
            Self::Number(n) if n.fract() == 0.0 => write!(f, "{n:.1}"),
            Self::Number(n) => write!(f, "{n}"),
            Self::String(s) => write!(f, "{s}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    And,
    Or,

    If,
    Else,
    For,
    While,

    True,
    False,

    Fn,
    Return,
    Class,
    This,

    Nil,

    Var,
    Print,
    Super,
}

impl Keyword {
    pub fn as_str(&self) -> &'static str {
        KEYWORDS
            .iter()
            .find(|(_, k)| k == self)
            .map(|(s, _)| *s)
            .expect("Keyword missing from KEYWORDS list")
    }

    #[cfg(test)]
    pub fn lexeme(&self) -> String {
        self.as_str().to_string()
    }
}

impl fmt::Display for Keyword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str().to_uppercase())
    }
}

impl FromStr for Keyword {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        KEYWORDS
            .iter()
            .find(|(name, _)| *name == s)
            .map(|(_, k)| *k)
            .ok_or(())
    }
}

pub fn build_lexemes_map(list: &[(&str, TokenType)]) -> HashMap<String, TokenType> {
    HashMap::from_iter(list.iter().map(|n| (n.0.to_owned(), n.1.clone())))
}

#[cfg(test)]
mod tests {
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
}
