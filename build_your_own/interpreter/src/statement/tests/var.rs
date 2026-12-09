use super::run_execute;
use crate::environment::{Environment, EnvironmentError};
use crate::evaluate::{EvaluationError, Value};
use crate::expression::{Expression, Literal};
use crate::statement::Statement;
use crate::token::{Token, TokenLiteral, TokenType};

#[test]
fn test_variable_declaration() {
    let mut env = Environment::new();
    let statement = Statement::Var(
        String::from("somevar"),
        Expression::Literal(Literal::Number(42.0)),
    );
    let (result, output) = run_execute(&statement, &mut env);
    assert_eq!(result, Ok(()));
    assert!(output.is_empty());
    assert_eq!(env.get("somevar").unwrap(), Value::Number(42.0));
}

#[test]
fn test_variable_definition_correct() {
    let mut env = Environment::new();
    let var_name = String::from("somevar");
    let value = 42.0;
    let statement = Statement::Var(
        var_name.clone(),
        Expression::Literal(Literal::Number(value)),
    );
    let (result, output) = run_execute(&statement, &mut env);
    assert_eq!(result, Ok(()));
    assert!(output.is_empty());
    assert_eq!(env.get(&var_name).unwrap(), Value::Number(value));
}

#[test]
fn test_variable_definition_incorrect() {
    let mut env = Environment::new();
    let var_name = String::from("somevar");
    let identifier_token = Token {
        ttype: TokenType::Identifier,
        lexeme: String::from("undefined"),
        literal: TokenLiteral::Null,
        line: 1,
    };
    let statement = Statement::Var(var_name.clone(), Expression::Variable(identifier_token));
    let (result, output) = run_execute(&statement, &mut env);
    assert!(matches!(result, Err(EvaluationError { .. })));
    assert!(output.is_empty());
    assert!(matches!(env.get(&var_name), Err(EnvironmentError { .. })));
}
