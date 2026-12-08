use super::super::*;
use super::dummy_binary_expression;

#[test]
fn test_evaluate_binary_greater_true() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(50.0)),
        TokenType::Greater,
        Expression::Literal(Literal::Number(8.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
}

#[test]
fn test_evaluate_binary_greater_false() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(8.0)),
        TokenType::Greater,
        Expression::Literal(Literal::Number(50.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
}

#[test]
fn test_evaluate_binary_greater_same_numbers() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::Greater,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
}

#[test]
fn test_evaluate_binary_greater_boolean() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::Greater,
        Expression::Literal(Literal::Boolean(true)),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_binary_greater_nil() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::Greater,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_binary_greater_strings() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("StringA"))),
        TokenType::Greater,
        Expression::Literal(Literal::String(String::from("StringB"))),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_binary_greater_equal_true() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(50.0)),
        TokenType::GreaterEqual,
        Expression::Literal(Literal::Number(8.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
}

#[test]
fn test_evaluate_binary_greater_equal_false() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(8.0)),
        TokenType::GreaterEqual,
        Expression::Literal(Literal::Number(50.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
}

#[test]
fn test_evaluate_binary_greater_equal_same_numbers() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::GreaterEqual,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
}

#[test]
fn test_evaluate_binary_greater_equal_boolean() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::GreaterEqual,
        Expression::Literal(Literal::Boolean(true)),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_binary_greater_equal_nil() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::GreaterEqual,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_binary_greater_equal_strings() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("StringA"))),
        TokenType::GreaterEqual,
        Expression::Literal(Literal::String(String::from("StringB"))),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_binary_less_true() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(8.0)),
        TokenType::Less,
        Expression::Literal(Literal::Number(50.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
}

#[test]
fn test_evaluate_binary_less_false() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(50.0)),
        TokenType::Less,
        Expression::Literal(Literal::Number(8.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
}

#[test]
fn test_evaluate_binary_less_same_numbers() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::Less,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
}

#[test]
fn test_evaluate_binary_less_boolean() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::Less,
        Expression::Literal(Literal::Boolean(true)),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_binary_less_nil() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::Less,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_binary_less_strings() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("StringA"))),
        TokenType::Less,
        Expression::Literal(Literal::String(String::from("StringB"))),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_binary_less_equal_true() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(8.0)),
        TokenType::LessEqual,
        Expression::Literal(Literal::Number(50.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
}

#[test]
fn test_evaluate_binary_less_equal_false() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(50.0)),
        TokenType::LessEqual,
        Expression::Literal(Literal::Number(8.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
}

#[test]
fn test_evaluate_binary_less_equal_same_numbers() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::LessEqual,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
}

#[test]
fn test_evaluate_binary_less_equal_boolean() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::LessEqual,
        Expression::Literal(Literal::Boolean(true)),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_binary_less_equal_nil() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::LessEqual,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}

#[test]
fn test_evaluate_binary_less_equal_strings() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("StringA"))),
        TokenType::LessEqual,
        Expression::Literal(Literal::String(String::from("StringB"))),
    );
    assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
}
