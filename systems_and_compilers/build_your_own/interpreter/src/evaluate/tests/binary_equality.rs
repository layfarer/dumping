use super::super::*;
use super::{dummy_binary_expression, dummy_unary_expression};

#[test]
fn test_equal_equal_same_numbers() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::EqualEqual,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(true)));
}

#[test]
fn test_equal_equal_different_numbers() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::EqualEqual,
        Expression::Literal(Literal::Number(8.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(false)));
}

#[test]
fn test_equal_equal_same_strings() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("StringA"))),
        TokenType::EqualEqual,
        Expression::Literal(Literal::String(String::from("StringA"))),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(true)));
}

#[test]
fn test_equal_equal_different_strings() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("StringA"))),
        TokenType::EqualEqual,
        Expression::Literal(Literal::String(String::from("StringB"))),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(false)));
}

#[test]
fn test_equal_equal_same_booleans() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Boolean(true)),
        TokenType::EqualEqual,
        Expression::Literal(Literal::Boolean(true)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(true)));
}

#[test]
fn test_equal_equal_different_booleans() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Boolean(true)),
        TokenType::EqualEqual,
        Expression::Literal(Literal::Boolean(false)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(false)));
}

#[test]
fn test_equal_equal_nil() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::EqualEqual,
        Expression::Literal(Literal::Nil),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(true)));
}

#[test]
fn test_equal_equal_number_string() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::EqualEqual,
        Expression::Literal(Literal::String(String::from("42"))),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(false)));
}
#[test]
fn test_equal_equal_nil_false() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::EqualEqual,
        Expression::Literal(Literal::Boolean(false)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(false)));
}

#[test]
fn test_equal_equal_zero_false() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(0.0)),
        TokenType::EqualEqual,
        Expression::Literal(Literal::Boolean(false)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(false)));
}

#[test]
fn test_equal_equal_expression_operand() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        dummy_binary_expression(
            Expression::Literal(Literal::Number(6.0)),
            TokenType::Star,
            Expression::Literal(Literal::Number(7.0)),
        ),
        TokenType::EqualEqual,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(true)));
}

#[test]
fn test_equal_equal_propagates_error() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Nil)),
        TokenType::EqualEqual,
        Expression::Literal(Literal::Nil),
    );
    assert!(matches!(evaluate(&expression, &mut env), Err(EvaluationError { .. })));
}

#[test]
fn test_bang_equal_same_numbers() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::BangEqual,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(false)));
}

#[test]
fn test_bang_equal_different_numbers() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::BangEqual,
        Expression::Literal(Literal::Number(8.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(true)));
}

#[test]
fn test_bang_equal_same_strings() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("StringA"))),
        TokenType::BangEqual,
        Expression::Literal(Literal::String(String::from("StringA"))),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(false)));
}

#[test]
fn test_bang_equal_different_strings() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("StringA"))),
        TokenType::BangEqual,
        Expression::Literal(Literal::String(String::from("StringB"))),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(true)));
}

#[test]
fn test_bang_equal_same_booleans() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Boolean(true)),
        TokenType::BangEqual,
        Expression::Literal(Literal::Boolean(true)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(false)));
}

#[test]
fn test_bang_equal_different_booleans() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Boolean(true)),
        TokenType::BangEqual,
        Expression::Literal(Literal::Boolean(false)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(true)));
}

#[test]
fn test_bang_equal_nil() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::BangEqual,
        Expression::Literal(Literal::Nil),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(false)));
}

#[test]
fn test_bang_equal_number_string() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::BangEqual,
        Expression::Literal(Literal::String(String::from("42"))),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(true)));
}

#[test]
fn test_bang_equal_nil_false() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::BangEqual,
        Expression::Literal(Literal::Boolean(false)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(true)));
}

#[test]
fn test_bang_equal_propagates_error() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::BangEqual,
        dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Nil)),
    );
    assert!(matches!(evaluate(&expression, &mut env), Err(EvaluationError { .. })));
}
