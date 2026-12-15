use super::*;

#[test]
fn test_literal_display_integer_number() {
    assert_eq!(Literal::Number(42.0).to_string(), "42.0");
}

#[test]
fn test_literal_display_decimal_number() {
    assert_eq!(Literal::Number(42.5).to_string(), "42.5");
}
