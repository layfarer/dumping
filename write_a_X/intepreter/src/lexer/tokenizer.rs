use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;

use super::token::{Token, TokenError, TokenResult, TokenType};

pub struct Tokenizer<'a> {
    pub iter: Peekable<Chars<'a>>,
    pub current_character: Option<char>,
    pub current_line: u16,
    pub errors: bool,
    pub sc_lexemes: HashMap<String, TokenType>,
    pub mc_lexemes: HashMap<String, TokenType>,
}

impl<'a> Tokenizer<'a> {
    fn advance(&mut self) -> Option<char> {
        self.current_character = self.iter.next();
        self.current_character
    }

    fn single_character_token(&mut self) -> Option<TokenResult> {
        let c = self.current_character?;
        let ttype = self.sc_lexemes.get(&String::from(c))?.clone();

        if ttype == TokenType::Newline {
            self.current_line += 1;
        }

        Some(Ok(Token {
            ttype,
            lexeme: c.to_string(),
            literal: "null".to_string(),
        }))
    }

    fn multi_character_token(&mut self) -> Option<TokenResult> {
        let c = self.current_character?;
        let &n = self.iter.peek()?;
        let full = [c, n].iter().collect::<String>();

        let ttype = self.mc_lexemes.get(&full)?.clone();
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

        Some(Ok(Token {
            ttype,
            lexeme: full,
            literal: "null".to_string(),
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
                        return Some(Ok(Token {
                            ttype: TokenType::String,
                            lexeme: s.clone(),
                            literal: s.trim_matches('"').to_owned(),
                        }));
                    }
                }
                None => {
                    self.errors = true;
                    return Some(Err(TokenError {
                        message: "Unterminated string.".to_string(),
                        line: self.current_line,
                    }));
                }
            }
        }
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = TokenResult;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.advance()?;
        if let Some(t) = self.multi_character_token() {
            return Some(t);
        }
        if let Some(t) = self.single_character_token() {
            return Some(t);
        }
        self.errors = true;
        Some(Err(TokenError {
            message: format!("Unexpected character: {current}"),
            line: self.current_line,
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
                literal: "null".to_string(),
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
                literal: "null".to_string()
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
            current_line: 1,
            errors: false,
            sc_lexemes: build_lexemes_map(LEXEMES),
            mc_lexemes: HashMap::new(),
        };

        let result: Vec<TokenResult> = t.collect();

        assert_eq!(
            result,
            [
                Ok(Token {
                    ttype: TokenType::Comma,
                    lexeme: ",".to_string(),
                    literal: "null".to_string(),
                }),
                Ok(Token {
                    ttype: TokenType::LParen,
                    lexeme: "(".to_string(),
                    literal: "null".to_string()
                }),
                Ok(Token {
                    ttype: TokenType::Plus,
                    lexeme: "+".to_string(),
                    literal: "null".to_string()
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
                    literal: "null".to_string(),
                }),
                Err(TokenError {
                    message: "Unexpected character: @".to_string(),
                    line: 1,
                }),
                Ok(Token {
                    ttype: TokenType::Plus,
                    lexeme: "+".to_string(),
                    literal: "null".to_string()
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
            current_line: 1,
            errors: false,
            sc_lexemes: build_lexemes_map(&[]),
            mc_lexemes: HashMap::new(),
        };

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

        let mut result = Vec::new();
        for tok in &mut t {
            result.push(tok);
        }

        assert_eq!(
            result,
            [Ok(Token {
                ttype: TokenType::Comment,
                lexeme: "//".to_string(),
                literal: "null".to_string()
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

        let mut res = Vec::new();
        for tok in &mut t {
            res.push(tok);
        }
        assert_eq!(
            res,
            [Ok(Token {
                ttype: TokenType::Newline,
                lexeme: "\n".to_string(),
                literal: "null".to_string()
            })]
        );
        assert_eq!(t.current_line, 2);
    }
}
