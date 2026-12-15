use crate::expression::{Expression, Literal};
use crate::statement::Statement;
use crate::token::{Keyword, Token, TokenLiteral, TokenType};

pub type ParserResult<T> = Result<T, ParserError>;

pub struct Parser {
    tokens: Vec<Token>,
    index: usize,
}

impl Parser {
    pub fn new(mut tokens: Vec<Token>) -> Self {
        if tokens.last().is_none_or(|t| t.ttype != TokenType::Eof) {
            tokens.push(Token::eof());
        }

        Self { tokens, index: 0 }
    }

    pub fn parse(&mut self) -> ParserResult<Vec<Statement>> {
        let mut statements = Vec::new();
        while !self.check_eof() {
            statements.push(self.statement()?);
        }
        Ok(statements)
    }

    // ===============================================================
    // statement parsing
    // ===============================================================

    pub fn statement(&mut self) -> ParserResult<Statement> {
        if let Some(print) = self.statement_print()? {
            return Ok(print);
        }
        if let Some(var) = self.statement_var()? {
            return Ok(var);
        }
        if let Some(block) = self.statement_block()? {
            return Ok(block);
        }
        self.statement_expression()
    }

    pub fn statement_print(&mut self) -> ParserResult<Option<Statement>> {
        if self
            .match_current(&[TokenType::Reserved(Keyword::Print)])
            .is_none()
        {
            return Ok(None);
        }
        let expression = self.expression()?;
        self.expect(&TokenType::Semicolon, "Invalid statement")?;
        Ok(Some(Statement::Print(expression)))
    }

    pub fn statement_expression(&mut self) -> ParserResult<Statement> {
        let expression = self.expression()?;
        self.expect(&TokenType::Semicolon, "Invalid statement")?;
        Ok(Statement::Expression(expression))
    }

    pub fn statement_var(&mut self) -> ParserResult<Option<Statement>> {
        if self
            .match_current(&[TokenType::Reserved(Keyword::Var)])
            .is_none()
        {
            return Ok(None);
        }
        let identifier = self
            .expect(&TokenType::Identifier, "Invalid statement")?
            .clone();
        let expression = match self.match_current(&[TokenType::Equal]) {
            Some(_) => self.expression()?,
            None => Expression::Literal(Literal::Nil),
        };
        self.expect(&TokenType::Semicolon, "invalid statement")?;

        Ok(Some(Statement::Var(identifier.lexeme, expression)))
    }

    pub fn statement_block(&mut self) -> ParserResult<Option<Statement>> {
        if self.match_current(&[TokenType::LBrace]).is_none() {
            return Ok(None);
        }
        let mut statements = Vec::new();
        while !self.check_current(&TokenType::RBrace) && !self.check_eof() {
            statements.push(self.statement()?);
        }
        self.expect(&TokenType::RBrace, "Invalid statement")?;
        Ok(Some(Statement::Block(statements)))
    }

    // ===============================================================
    // expression parsing
    // ===============================================================

    pub fn expression(&mut self) -> ParserResult<Expression> {
        self.assignment()
    }

    fn assignment(&mut self) -> ParserResult<Expression> {
        let left = self.equality()?;
        let Some(token) = self.match_current(&[TokenType::Equal]) else {
            return Ok(left);
        };
        let token = token.clone();
        let right = self.assignment()?;
        match left {
            Expression::Variable(identifier) => Ok(Expression::Assignment {
                identifier,
                expression: Box::new(right),
            }),
            _ => Err(ParserError {
                message: "Invalid assignment target".to_string(),
                token,
            }),
        }
    }

    fn equality(&mut self) -> ParserResult<Expression> {
        self.binary(
            &[TokenType::BangEqual, TokenType::EqualEqual],
            Self::comparison,
        )
    }

    fn comparison(&mut self) -> ParserResult<Expression> {
        self.binary(
            &[
                TokenType::Greater,
                TokenType::GreaterEqual,
                TokenType::Less,
                TokenType::LessEqual,
            ],
            Self::term,
        )
    }

    fn term(&mut self) -> ParserResult<Expression> {
        self.binary(&[TokenType::Plus, TokenType::Minus], Self::factor)
    }

    fn factor(&mut self) -> ParserResult<Expression> {
        self.binary(&[TokenType::Slash, TokenType::Star], Self::unary)
    }

    fn unary(&mut self) -> ParserResult<Expression> {
        if let Some(tok) = self.match_current(&[TokenType::Bang, TokenType::Minus]) {
            return Ok(Expression::Unary {
                operator: tok.clone(),
                right: Box::new(self.unary()?),
            });
        }
        self.primary()
    }

    fn primary(&mut self) -> ParserResult<Expression> {
        if self.match_current(&[TokenType::LParen]).is_some() {
            let group = self.expression()?;
            self.expect(&TokenType::RParen, "Missing closing round bracker ')'")?;
            return Ok(Expression::Group(Box::new(group)));
        }
        let c = self.current_token();

        let result = match (&c.ttype, &c.literal) {
            (TokenType::Number, TokenLiteral::Number(n)) => {
                Expression::Literal(Literal::Number(*n))
            }
            (TokenType::Reserved(s), _) => match s {
                Keyword::True => Expression::Literal(Literal::Boolean(true)),
                Keyword::False => Expression::Literal(Literal::Boolean(false)),
                Keyword::Nil => Expression::Literal(Literal::Nil),
                _ => {
                    return Err(ParserError {
                        message: "Invalid primary token".to_string(),
                        token: c.clone(),
                    });
                }
            },
            (TokenType::String, TokenLiteral::String(s)) => {
                Expression::Literal(Literal::String(s.to_string()))
            }
            (TokenType::Identifier, _) => Expression::Variable(c.clone()),
            _ => {
                eprintln!("Invalid token {c}");
                return Err(ParserError {
                    message: "Invalid primary token".to_string(),
                    token: c.clone(),
                });
            }
        };

        self.consume();
        Ok(result)
    }

    fn binary(
        &mut self,
        operators: &[TokenType],
        next: fn(&mut Self) -> ParserResult<Expression>,
    ) -> ParserResult<Expression> {
        let mut expression = next(self)?;

        while let Some(t) = self.match_current(operators) {
            let operator = t.clone();
            let right = next(self)?;

            expression = Expression::Binary {
                left: Box::new(expression),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expression)
    }

    // ===============================================================
    // helpers
    // ===============================================================

    fn expect(&mut self, token_type: &TokenType, message: &str) -> ParserResult<&Token> {
        if !self.check_current(token_type) {
            return Err(ParserError {
                message: message.to_string(),
                token: self.current_token().clone(),
            });
        }

        Ok(self.consume())
    }

    fn current_token(&self) -> &Token {
        &self.tokens[self.index]
    }

    fn consume(&mut self) -> &Token {
        let previous = self.index;
        self.current_token()
            .ttype
            .ne(&TokenType::Eof)
            .then(|| self.index += 1);
        &self.tokens[previous]
    }

    fn match_current(&mut self, token_types: &[TokenType]) -> Option<&Token> {
        token_types
            .iter()
            .any(|ttype| self.check_current(ttype))
            .then(|| self.consume())
    }

    fn check_current(&self, token_type: &TokenType) -> bool {
        let current_token = self.current_token();
        current_token.ttype != TokenType::Eof && current_token.ttype == *token_type
    }

    fn check_eof(&self) -> bool {
        self.current_token().ttype == TokenType::Eof
    }
}

#[derive(Debug, PartialEq)]
pub struct ParserError {
    pub message: String,
    pub token: Token,
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[line {}] Error: {} - Token: {}",
            self.token.line, self.message, self.token.lexeme
        )
    }
}

#[cfg(test)]
mod tests;
