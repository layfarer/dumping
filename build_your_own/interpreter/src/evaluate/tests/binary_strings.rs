use super::super::*;
use super::dummy_binary_expression;

#[test]
fn test_evaluate_binary_plus_strings() {
    let mut env = Environment::new();
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("StringA"))),
        TokenType::Plus,
        Expression::Literal(Literal::String(String::from("StringB"))),
    );
    assert_eq!(
        evaluate(&expression, &mut env),
        Ok(Value::String(String::from("StringAStringB")))
    );
}
