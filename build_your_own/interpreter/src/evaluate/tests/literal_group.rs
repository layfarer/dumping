use super::super::*;

#[test]
fn test_evaluate_literal_true() {
    let mut env = Environment::new();
    let expression = Expression::Literal(Literal::Boolean(true));
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(true)));
}

#[test]
fn test_evaluate_literal_false() {
    let mut env = Environment::new();
    let expression = Expression::Literal(Literal::Boolean(false));
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Boolean(false)));
}

#[test]
fn test_evaluate_literal_nil() {
    let mut env = Environment::new();
    let expression = Expression::Literal(Literal::Nil);
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Nil));
}

#[test]
fn test_evaluate_literal_number_integer() {
    let mut env = Environment::new();
    let expression = Expression::Literal(Literal::Number(42.0));
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(42.0)));
}

#[test]
fn test_evaluate_literal_number_float() {
    let mut env = Environment::new();
    let expression = Expression::Literal(Literal::Number(42.5));
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(42.5)));
}
#[test]
fn test_evaluate_literal_string() {
    let mut env = Environment::new();
    let expression = Expression::Literal(Literal::String("hello rust".to_string()));
    assert_eq!(
        evaluate(&expression, &mut env),
        Ok(Value::String("hello rust".to_string()))
    );
}

#[test]
fn test_evaluate_group() {
    let mut env = Environment::new();
    let expression = Expression::Group(Box::new(Expression::Literal(Literal::Number(42.5))));
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(42.5)));
}

#[test]
fn test_evaluate_group_nested() {
    let mut env = Environment::new();
    let expression = Expression::Group(Box::new(Expression::Group(Box::new(Expression::Literal(
        Literal::Number(42.5),
    )))));
    assert_eq!(evaluate(&expression, &mut env), Ok(Value::Number(42.5)));
}
