use super::run_execute;
use crate::environment::{Environment, EnvironmentError};
use crate::evaluate::{EvaluationError, Value};
use crate::expression::Expression;
use crate::statement::Statement;
use crate::token::{Token, TokenLiteral, TokenType};

#[test]
fn test_print_correct() {
    let mut env = Environment::new();
    let var_name = String::from("somevar");
    let var_value = Value::Number(42.0);
    env.define(var_name.clone(), var_value.clone());
    let identifier_token = Token {
        ttype: TokenType::Identifier,
        lexeme: var_name.clone(),
        literal: TokenLiteral::Null,
        line: 1,
    };
    let statement = Statement::Print(Expression::Variable(identifier_token));
    let (result, output) = run_execute(&statement, &mut env);
    assert_eq!(result, Ok(()));
    assert_eq!(output, vec![var_value.clone()]);
    assert_eq!(env.get(&var_name).unwrap(), var_value);
}

#[test]
fn test_print_incorrect() {
    let mut env = Environment::new();
    let var_name = String::from("somevar");
    let identifier_token = Token {
        ttype: TokenType::Identifier,
        lexeme: var_name.clone(),
        literal: TokenLiteral::Null,
        line: 1,
    };
    let statement = Statement::Print(Expression::Variable(identifier_token));
    let (result, output) = run_execute(&statement, &mut env);
    assert!(matches!(result, Err(EvaluationError { .. })));
    assert!(output.is_empty());
    assert!(matches!(env.get(&var_name), Err(EnvironmentError { .. })));
}
