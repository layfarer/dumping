use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;

use crate::lexer::token::{
    Keyword, MULTI_CHARACTER_LEXEMES, SINGLE_CHARACTER_LEXEMES, Token, TokenError, TokenLiteral,
    TokenResult, TokenType, build_lexemes_map,
};

pub struct Tokenizer<'a> {
    pub iter: Peekable<Chars<'a>>,
    pub current_character: Option<char>,
    pub current_line: u16,
    pub errors: bool,
    pub sc_lexemes: HashMap<String, TokenType>,
    pub mc_lexemes: HashMap<String, TokenType>,
}

impl<'a> Tokenizer<'a> {
    pub fn advance(&mut self) -> Option<char> {
        self.current_character = self.iter.next();
        self.current_character
    }

    fn single_character_token(&mut self) -> Option<TokenResult> {
        let c = self.current_character?;
        let ttype = self.sc_lexemes.get(&String::from(c))?.clone();
        let token_line = self.current_line;

        if ttype == TokenType::Newline {
            self.current_line += 1;
        }
        self.advance();

        Some(Ok(Token {
            ttype,
            lexeme: c.to_string(),
            literal: TokenLiteral::Null,
            line: token_line,
        }))
    }

    fn multi_character_token(&mut self) -> Option<TokenResult> {
        let c = self.current_character?;
        let &n = self.iter.peek()?;
        let full = [c, n].iter().collect::<String>();

        let ttype = self.mc_lexemes.get(&full)?.clone();
        let token_line = self.current_line;

        if ttype == TokenType::Comment {
            while let Some(v) = self.advance() {
                if v == '\n' {
                    break;
                }
            }
            self.current_line += 1;
        } else {
            self.advance();
        }
        self.advance();

        Some(Ok(Token {
            ttype,
            lexeme: full,
            literal: TokenLiteral::Null,
            line: token_line,
        }))
    }

    fn string(&mut self) -> Option<TokenResult> {
        let c = self.current_character?;
        if c != '"' {
            return None;
        }
        let mut s = c.to_string();
        loop {
            self.advance();
            match self.current_character {
                Some(v) => {
                    s.push(v);
                    if v == '"' {
                        self.advance();
                        return Some(Ok(Token {
                            ttype: TokenType::String,
                            lexeme: s.clone(),
                            literal: TokenLiteral::String(s.trim_matches('"').to_owned()),
                            line: self.current_line,
                        }));
                    }
                }
                None => {
                    self.errors = true;
                    return Some(Err(TokenError {
                        message: "Unterminated string".to_string(),
                        line: self.current_line,
                    }));
                }
            }
        }
    }

    fn number(&mut self) -> Option<TokenResult> {
        let first = self.current_character.filter(char::is_ascii_digit)?;

        let mut lexeme = first.to_string();
        let mut seen_dot = false;

        loop {
            self.advance();
            match self.current_character {
                Some(c) if c.is_ascii_digit() => lexeme.push(c),
                Some('.') if !seen_dot && self.iter.peek().is_some_and(char::is_ascii_digit) => {
                    seen_dot = true;
                    lexeme.push('.');
                }
                _ => break,
            }
        }

        let value: f64 = lexeme
            .parse()
            .expect("tokenizer produced an invalid number lexeme");

        Some(Ok(Token {
            ttype: TokenType::Number,
            lexeme,
            literal: TokenLiteral::Number(value),
            line: self.current_line,
        }))
    }

    fn identifier(&mut self) -> Option<TokenResult> {
        let c = self.current_character?;
        if !c.is_ascii_alphabetic() && c != '_' {
            return None;
        }
        let mut lexeme = c.to_string();

        loop {
            self.advance();
            match self.current_character {
                Some(v) if v.is_ascii_alphanumeric() || v == '_' => lexeme.push(v),
                _ => break,
            }
        }

        if let Ok(kw) = lexeme.parse::<Keyword>() {
            return Some(Ok(Token {
                ttype: TokenType::Reserved(kw),
                lexeme,
                literal: TokenLiteral::Null,
                line: self.current_line,
            }));
        }

        Some(Ok(Token {
            ttype: TokenType::Identifier,
            lexeme,
            literal: TokenLiteral::Null,
            line: self.current_line,
        }))
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = TokenResult;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.current_character?;

        self.identifier()
            .or_else(|| self.number())
            .or_else(|| self.string())
            .or_else(|| self.multi_character_token())
            .or_else(|| self.single_character_token())
            .or_else(|| {
                self.errors = true;
                self.advance();

                Some(Err(TokenError {
                    message: format!("Unexpected character: {current}"),
                    line: self.current_line,
                }))
            })
    }
}

pub fn tokenize(chars: Peekable<Chars>) -> Vec<TokenResult> {
    let mut t = Tokenizer {
        iter: chars,
        current_character: None,
        current_line: 1,
        errors: false,
        sc_lexemes: build_lexemes_map(SINGLE_CHARACTER_LEXEMES),
        mc_lexemes: build_lexemes_map(MULTI_CHARACTER_LEXEMES),
    };
    t.advance();

    let mut results: Vec<TokenResult> = t
        .filter(|item| !matches!(item, Ok(token) if token.ttype.is_trivia()))
        .collect();

    results.push(Ok(Token {
        ttype: TokenType::Eof,
        lexeme: "".to_string(),
        literal: TokenLiteral::Null,
        line: 1,
    }));

    results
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
}

#[cfg(test)]
mod tokenize_tests {
    use super::*;

    #[test]
    fn test_tokenize() {
        let results: Vec<TokenResult> = tokenize("for(==)".chars().peekable());
        assert_eq!(
            results,
            [
                Ok(Token {
                    ttype: TokenType::Reserved(Keyword::For),
                    lexeme: "for".to_string(),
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
                    ttype: TokenType::EqualEqual,
                    lexeme: "==".to_string(),
                    literal: TokenLiteral::Null,
                    line: 1,
                }),
                Ok(Token {
                    ttype: TokenType::RParen,
                    lexeme: ")".to_string(),
                    literal: TokenLiteral::Null,
                    line: 1,
                }),
                Ok(Token {
                    ttype: TokenType::Eof,
                    lexeme: "".to_string(),
                    literal: TokenLiteral::Null,
                    line: 1,
                }),
            ]
        );
    }
}
