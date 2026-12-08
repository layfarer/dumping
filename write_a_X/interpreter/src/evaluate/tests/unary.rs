use super::super::*;
use super::dummy_unary_expression;

#[test]
fn test_evaluate_unary_bang_true() {
    let expression =
        dummy_unary_expression(TokenType::Bang, Expression::Literal(Literal::Boolean(true)));
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
}

#[test]
fn test_evaluate_unary_bang_false() {
    let expression = dummy_unary_expression(
        TokenType::Bang,
        Expression::Literal(Literal::Boolean(false)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
}

#[test]
fn test_evaluate_unary_bang_number() {
    let expression =
        dummy_unary_expression(TokenType::Bang, Expression::Literal(Literal::Number(42.0)));
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
}

#[test]
fn test_evaluate_unary_bang_zero() {
    let expression =
        dummy_unary_expression(TokenType::Bang, Expression::Literal(Literal::Number(0.0)));
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
}

#[test]
fn test_evaluate_unary_bang_nil() {
    let expression = dummy_unary_expression(TokenType::Bang, Expression::Literal(Literal::Nil));
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
}

#[test]
fn test_evaluate_unary_double_bang_boolean() {
    let expression = dummy_unary_expression(
        TokenType::Bang,
        dummy_unary_expression(TokenType::Bang, Expression::Literal(Literal::Boolean(true))),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
}

#[test]
fn test_evaluate_unary_minus_number() {
    let expression =
        dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Number(42.0)));
    assert_eq!(evaluate(&expression), Ok(Value::Number(-42.0)));
}

#[test]
fn test_evaluate_unary_double_minus_number() {
    let expression = dummy_unary_expression(
        TokenType::Minus,
        dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Number(42.0))),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Number(42.0)));
}

#[test]
fn test_evaluate_unary_minus_group() {
    let expression = dummy_unary_expression(
        TokenType::Minus,
        Expression::Group(Box::new(Expression::Literal(Literal::Number(42.0)))),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Number(-42.0)));
}

#[test]
fn test_evaluate_unary_minus_boolean() {
    let expression = dummy_unary_expression(
        TokenType::Minus,
        Expression::Literal(Literal::Boolean(true)),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_unary_minus_string() {
    let expression = dummy_unary_expression(
        TokenType::Minus,
        Expression::Literal(Literal::String(String::from("Some string"))),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_unary_minus_nil() {
    let expression =
        dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Nil));
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_unary_propagates_error() {
    let expression = dummy_unary_expression(
        TokenType::Bang,
        dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Nil)),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}
