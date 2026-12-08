use super::super::*;
use super::dummy_binary_expression;

#[test]
fn test_evaluate_binary_plus_strings() {
    let expression = dummy_binary_expression(
        Expression::Literal(Literal::String(String::from("StringA"))),
        TokenType::Plus,
        Expression::Literal(Literal::String(String::from("StringB"))),
    );
    assert_eq!(
        evaluate(&expression),
        Ok(Value::String(String::from("StringAStringB")))
    );
}
