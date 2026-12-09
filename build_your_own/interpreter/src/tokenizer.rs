use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;

use crate::token::{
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

    results.push(Ok(Token::eof()));
    results
}

#[cfg(test)]
mod tests;
