use super::*;
use crate::test_utils::dummy_token;

mod binary_arithmetic;
mod binary_comparisons;
mod binary_equality;
mod binary_strings;
mod literal_group;
mod unary;
mod variable;

pub(super) fn dummy_unary_expression(ttype: TokenType, right: Expression) -> Expression {
    Expression::Unary {
        operator: dummy_token(ttype),
        right: Box::new(right),
    }
}

pub(super) fn dummy_binary_expression(
    left: Expression,
    ttype: TokenType,
    right: Expression,
) -> Expression {
    Expression::Binary {
        left: Box::new(left),
        operator: dummy_token(ttype),
        right: Box::new(right),
    }
}

pub(super) fn dummy_variable_expression(name: &str, line: u16) -> Expression {
    Expression::Variable(Token {
        lexeme: name.to_owned(),
        line,
        ..dummy_token(TokenType::Identifier)
    })
}
