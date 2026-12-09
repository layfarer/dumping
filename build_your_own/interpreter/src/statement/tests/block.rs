use super::run_execute;
use crate::environment::{Environment, EnvironmentError};
use crate::evaluate::{EvaluationError, Value};
use crate::expression::{Expression, Literal};
use crate::statement::Statement;
use crate::token::{Token, TokenLiteral, TokenType};

#[test]
fn test_empty() {
    let mut env = Environment::new();
    let statement = Statement::Block(vec![]);
    let (result, output) = run_execute(&statement, &mut env);
    assert_eq!(result, Ok(()));
    assert!(output.is_empty());
}

#[test]
fn test_correct() {
    let mut env = Environment::new();
    let value = 42.0;
    let statement = Statement::Block(vec![Statement::Print(Expression::Literal(
        Literal::Number(value),
    ))]);
    let (result, output) = run_execute(&statement, &mut env);
    assert!(result.is_ok());
    assert_eq!(output, vec![Value::Number(value)]);
}

#[test]
fn test_incorrect() {
    let mut env = Environment::new();
    let var_name = String::from("somevar");
    let identifier_token = Token {
        ttype: TokenType::Identifier,
        lexeme: var_name,
        literal: TokenLiteral::Null,
        line: 1,
    };
    let statement = Statement::Block(vec![Statement::Print(Expression::Variable(
        identifier_token,
    ))]);
    let (result, output) = run_execute(&statement, &mut env);
    assert!(matches!(result, Err(EvaluationError { .. })));
    assert!(output.is_empty());
}

#[test]
fn test_output_order() {
    let mut env = Environment::new();
    let value1 = 41.0;
    let value2 = 42.0;
    let value3 = 43.0;
    let statement = Statement::Block(vec![
        Statement::Print(Expression::Literal(Literal::Number(value1))),
        Statement::Print(Expression::Literal(Literal::Number(value2))),
        Statement::Print(Expression::Literal(Literal::Number(value3))),
    ]);
    let (result, output) = run_execute(&statement, &mut env);
    assert_eq!(result, Ok(()));
    assert_eq!(
        output,
        vec![
            Value::Number(value1),
            Value::Number(value2),
            Value::Number(value3),
        ]
    );
}

#[test]
fn test_error_stops_execution() {
    let mut env = Environment::new();
    let identifier_token = Token {
        ttype: TokenType::Identifier,
        lexeme: String::from("undefined"),
        literal: TokenLiteral::Null,
        line: 1,
    };
    let value1 = 41.0;
    let value2 = 42.0;
    let value3 = 43.0;
    let statement = Statement::Block(vec![
        Statement::Print(Expression::Literal(Literal::Number(value1))),
        Statement::Print(Expression::Literal(Literal::Number(value2))),
        Statement::Print(Expression::Variable(identifier_token)),
        Statement::Print(Expression::Literal(Literal::Number(value3))),
    ]);
    let (result, output) = run_execute(&statement, &mut env);
    assert!(matches!(result, Err(EvaluationError { .. })));
    assert_eq!(output, vec![Value::Number(value1), Value::Number(value2)]);
}

#[test]
fn test_share_environment() {
    let mut env = Environment::new();
    let var_name = String::from("somevar");
    let var_value = 42.0;
    let identifier_token = Token {
        ttype: TokenType::Identifier,
        lexeme: var_name.clone(),
        literal: TokenLiteral::Null,
        line: 1,
    };
    let statement = Statement::Block(vec![
        Statement::Var(var_name, Expression::Literal(Literal::Number(var_value))),
        Statement::Print(Expression::Variable(identifier_token)),
    ]);
    let (result, output) = run_execute(&statement, &mut env);
    assert_eq!(result, Ok(()));
    assert_eq!(output, vec![Value::Number(var_value)]);
}

#[test]
fn test_define_variable_is_local() {
    let mut env = Environment::new();
    let var_name = String::from("somevar");
    let var_value = 42.0;
    let statement = Statement::Block(vec![Statement::Var(
        var_name.clone(),
        Expression::Literal(Literal::Number(var_value)),
    )]);
    let (result, output) = run_execute(&statement, &mut env);
    assert_eq!(result, Ok(()));
    assert!(output.is_empty());
    assert!(matches!(env.get(&var_name), Err(EnvironmentError { .. })));
}

#[test]
fn test_define_variable_shadows_parent() {
    let mut env = Environment::new();
    let var_name = String::from("somevar");
    env.define(var_name.clone(), Value::Boolean(true));
    let var_value = 42.0;
    let identifier_token = Token {
        ttype: TokenType::Identifier,
        lexeme: var_name.clone(),
        literal: TokenLiteral::Null,
        line: 1,
    };
    let statement = Statement::Block(vec![
        Statement::Var(
            var_name.clone(),
            Expression::Literal(Literal::Number(var_value)),
        ),
        Statement::Print(Expression::Variable(identifier_token)),
    ]);
    let (result, output) = run_execute(&statement, &mut env);
    assert_eq!(result, Ok(()));
    assert_eq!(output, vec![Value::Number(var_value)]);
    assert_eq!(env.get(&var_name).unwrap(), Value::Boolean(true));
}

#[test]
fn test_read_variable_from_parent() {
    let mut env = Environment::new();
    let var_name = String::from("somevar");
    env.define(var_name.clone(), Value::Boolean(true));
    let identifier_token = Token {
        ttype: TokenType::Identifier,
        lexeme: var_name,
        literal: TokenLiteral::Null,
        line: 1,
    };
    let statement = Statement::Block(vec![Statement::Print(Expression::Variable(
        identifier_token,
    ))]);
    let (result, output) = run_execute(&statement, &mut env);
    assert_eq!(result, Ok(()));
    assert_eq!(output, vec![Value::Boolean(true)]);
}

#[test]
fn test_assign_variable_affects_parent() {
    let mut env = Environment::new();
    let var_name = String::from("somevar");
    env.define(var_name.clone(), Value::Boolean(true));
    let identifier_token = Token {
        ttype: TokenType::Identifier,
        lexeme: var_name.clone(),
        literal: TokenLiteral::Null,
        line: 1,
    };
    let statement = Statement::Block(vec![Statement::Expression(Expression::Assignment {
        identifier: identifier_token,
        expression: Box::new(Expression::Literal(Literal::Boolean(false))),
    })]);
    let (result, output) = run_execute(&statement, &mut env);
    assert_eq!(result, Ok(()));
    assert!(output.is_empty());
    assert_eq!(env.get(&var_name).unwrap(), Value::Boolean(false));
}
