use crate::token::{Token, TokenLiteral, TokenType};

pub(crate) fn dummy_token(ttype: TokenType) -> Token {
    Token {
        ttype,
        lexeme: String::new(),
        literal: TokenLiteral::Null,
        line: 1,
    }
}
