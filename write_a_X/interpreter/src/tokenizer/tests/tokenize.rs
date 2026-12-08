use super::super::*;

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
            Ok(Token::eof()),
        ]
    );
}
