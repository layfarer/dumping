use super::super::*;
use super::{dummy_binary_expression, dummy_unary_expression};

#[test]
fn test_evaluate_binary_star_integer() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(6.0)),
        TokenType::Star,
        Expression::Literal(Literal::Number(7.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(42.0)));
}

#[test]
fn test_evaluate_binary_star_float() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(2.5)),
        TokenType::Star,
        Expression::Literal(Literal::Number(4.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(10.0)));
}

#[test]
fn test_evaluate_binary_slash() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::Slash,
        Expression::Literal(Literal::Number(6.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(7.0)));
}

#[test]
fn test_evaluate_binary_slash_float_result() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(7.0)),
        TokenType::Slash,
        Expression::Literal(Literal::Number(2.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(3.5)));
}

#[test]
fn test_evaluate_binary_chain() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::Slash,
            Expression::Literal(Literal::Number(6.0)),
        ),
        TokenType::Star,
        Expression::Literal(Literal::Number(2.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(14.0)));
}

#[test]
fn test_evaluate_binary_group_operand() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::Slash,
        Expression::Group(Box::new(dummy_binary_expression(
            Expression::Literal(Literal::Number(6.0)),
            TokenType::Star,
            Expression::Literal(Literal::Number(2.0)),
        ))),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(3.5)));
}

#[test]
fn test_evaluate_binary_unary_operand() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Number(6.0))),
        TokenType::Star,
        Expression::Literal(Literal::Number(7.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(-42.0)));
}

#[test]
fn test_evaluate_binary_propagates_error_left() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Nil)),
        TokenType::Star,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_propagates_error_right() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::Star,
        dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Nil)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_star_boolean() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::Star,
        Expression::Literal(Literal::Boolean(true)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_star_string() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("Some string"))),
        TokenType::Star,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_star_nil() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::Star,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_slash_boolean() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::Slash,
        Expression::Literal(Literal::Boolean(true)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_slash_string() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("Some string"))),
        TokenType::Slash,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_slash_nil() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::Slash,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_minus_integer() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(50.0)),
        TokenType::Minus,
        Expression::Literal(Literal::Number(8.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(42.0)));
}

#[test]
fn test_evaluate_binary_minus_float() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(5.5)),
        TokenType::Minus,
        Expression::Literal(Literal::Number(2.25)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(3.25)));
}

#[test]
fn test_evaluate_binary_minus_negative_result() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(8.0)),
        TokenType::Minus,
        Expression::Literal(Literal::Number(50.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(-42.0)));
}

#[test]
fn test_evaluate_binary_minus_boolean() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::Minus,
        Expression::Literal(Literal::Boolean(true)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_minus_nil() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::Minus,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_minus_strings() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("StringA"))),
        TokenType::Minus,
        Expression::Literal(Literal::String(String::from("StringB"))),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_plus_integer() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(34.0)),
        TokenType::Plus,
        Expression::Literal(Literal::Number(8.0)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(42.0)));
}

#[test]
fn test_evaluate_binary_plus_float() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(1.25)),
        TokenType::Plus,
        Expression::Literal(Literal::Number(2.5)),
    );
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(3.75)));
}

#[test]
fn test_evaluate_binary_plus_boolean() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Number(42.0)),
        TokenType::Plus,
        Expression::Literal(Literal::Boolean(true)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}

#[test]
fn test_evaluate_binary_plus_nil() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::Nil),
        TokenType::Plus,
        Expression::Literal(Literal::Number(42.0)),
    );
    assert!(matches!(
        evaluate(&expression, &mut env),
        Err(EvaluationError { .. })
    ));
}
