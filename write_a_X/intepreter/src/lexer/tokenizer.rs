use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;

use super::token::{Token, TokenError, TokenResult, TokenType};

pub struct Tokenizer<'a> {
    pub iter: Peekable<Chars<'a>>,
    pub current_character: Option<char>,
    pub errors: bool,
    pub sc_lexemes: HashMap<String, TokenType>,
}

impl<'a> Tokenizer<'a> {
    fn tokenize(&self) -> Option<TokenResult> {
        let c = self.current_character?;
        let ttype = self.sc_lexemes.get(&String::from(c))?.clone();
        Some(Ok(Token {
            ttype,
            lexeme: String::from(c),
            literal: String::from("null"),
        }))
    }

    fn advance(&mut self) -> Option<char> {
        self.current_character = self.iter.next();
        self.current_character
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = TokenResult;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.advance()?;
        if let Some(t) = self.tokenize() {
            return Some(t);
        }
        self.errors = true;
        Some(Err(TokenError {
            message: format!("Unexpected character: {current}"),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::token::build_lexemes_map;

    #[test]
    fn test_advance() {
        let mut t = Tokenizer {
            iter: "Some string".chars().peekable(),
            current_character: None,
            errors: false,
            sc_lexemes: HashMap::new(),
        };

        t.advance();
        let character = t.advance();

        assert_eq!(t.current_character, Some('o'));
        assert_eq!(character, Some('o'));
    }

    #[test]
    fn test_tokenize_no_current_character() {
        let t = Tokenizer {
            iter: "Some string".chars().peekable(),
            current_character: None,
            errors: false,
            sc_lexemes: HashMap::new(),
        };

        assert!(t.tokenize().is_none());
    }

    #[test]
    fn test_tokenize_valid_character() {
        let mut t = Tokenizer {
            iter: ",".chars().peekable(),
            current_character: None,
            errors: false,
            sc_lexemes: build_lexemes_map(&[(",", TokenType::Comma)]),
        };

        t.advance();
        let token = t.tokenize();

        assert!(token.is_some_and(|res| res.is_ok_and(|tok| tok
            == Token {
                ttype: TokenType::Comma,
                lexeme: String::from(","),
                literal: String::from("null"),
            })))
    }

    #[test]
    fn test_tokenize_invalid_character() {
        let mut t = Tokenizer {
            iter: "@".chars().peekable(),
            current_character: None,
            errors: false,
            sc_lexemes: build_lexemes_map(&[(",", TokenType::Comma)]),
        };

        t.advance();
        let token = t.tokenize();

        assert!(token.is_none());
    }
}

#[cfg(test)]
mod iterator_tests {
    use super::*;
    use crate::lexer::token::build_lexemes_map;

    #[test]
    fn test_valid_characters() {
        const LEXEMES: &[(&str, TokenType)] = &[
            (",", TokenType::Comma),
            ("(", TokenType::LParen),
            ("+", TokenType::Plus),
        ];

        let t = Tokenizer {
            iter: ",(+".chars().peekable(),
            current_character: None,
            errors: false,
            sc_lexemes: build_lexemes_map(LEXEMES),
        };

        let result: Vec<TokenResult> = t.collect();

        assert_eq!(
            result,
            [
                Ok(Token {
                    ttype: TokenType::Comma,
                    lexeme: String::from(","),
                    literal: String::from("null"),
                }),
                Ok(Token {
                    ttype: TokenType::LParen,
                    lexeme: String::from("("),
                    literal: String::from("null")
                }),
                Ok(Token {
                    ttype: TokenType::Plus,
                    lexeme: String::from("+"),
                    literal: String::from("null")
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
            errors: false,
            sc_lexemes: build_lexemes_map(LEXEMES),
        };

        let mut result: Vec<TokenResult> = Vec::new();
        for token in &mut t {
            result.push(token);
        }

        assert_eq!(
            result,
            [
                Ok(Token {
                    ttype: TokenType::Comma,
                    lexeme: String::from(","),
                    literal: String::from("null"),
                }),
                Err(TokenError {
                    message: "Unexpected character: @".to_string()
                }),
                Ok(Token {
                    ttype: TokenType::Plus,
                    lexeme: String::from("+"),
                    literal: String::from("null")
                }),
            ]
        );
        assert!(t.errors);
    }

    #[test]
    fn test_empty_input() {
        let t = Tokenizer {
            iter: "".chars().peekable(),
            current_character: None,
            errors: false,
            sc_lexemes: HashMap::new(),
        };

        let result: Vec<TokenResult> = t.collect();
        assert_eq!(result, []);
    }
}
