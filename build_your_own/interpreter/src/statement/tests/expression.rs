use super::run_execute;
use crate::environment::Environment;
use crate::evaluate::Value;
use crate::expression::{Expression, Literal};
use crate::statement::Statement;
use crate::token::{Token, TokenLiteral, TokenType};

#[test]
fn test_expression_correct() {
    let mut env = Environment::new();
    let var_name = String::from("somevar");
    let var_value = 42.0;
    env.define(var_name.clone(), Value::Boolean(true));
    let identifier_token = Token {
        ttype: TokenType::Identifier,
        lexeme: var_name.clone(),
        literal: TokenLiteral::Null,
        line: 1,
    };
    let statement = Statement::Expression(Expression::Assignment {
        identifier: identifier_token,
        expression: Box::new(Expression::Literal(Literal::Number(var_value))),
    });
    let (result, output) = run_execute(&statement, &mut env);
    assert_eq!(result, Ok(()));
    assert!(output.is_empty());
}
