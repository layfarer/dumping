use crate::expression::{Expression, Literal};
use crate::token::{Token, TokenType};

pub type EvaluationResult<T> = Result<T, EvaluationError>;

#[derive(Debug, PartialEq)]
pub enum Value {
    Boolean(bool),
    Nill,
    Number(f64),
    String(String),
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Boolean(b) => write!(f, "{b}"),
            Self::Nill => f.write_str("nil"),
            Self::Number(n) => write!(f, "{n}"),
            Self::String(s) => f.write_str(s),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct EvaluationError {
    pub message: String,
    pub line: u16,
}

impl std::fmt::Display for EvaluationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\n[line {}]", self.message, self.line)
    }
}

impl EvaluationError {
    fn new(line: u16, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            line,
        }
    }
}

pub fn evaluate(expression: &Expression) -> EvaluationResult<Value> {
    match expression {
        Expression::Binary {
            left,
            operator,
            right,
        } => evaluate_binary(operator, left, right),
        Expression::Group(g) => evaluate(g),
        Expression::Literal(Literal::Boolean(b)) => Ok(Value::Boolean(*b)),
        Expression::Literal(Literal::Nil) => Ok(Value::Nill),
        Expression::Literal(Literal::Number(n)) => Ok(Value::Number(*n)),
        Expression::Literal(Literal::String(s)) => Ok(Value::String(s.to_owned())),
        Expression::Unary { operator, right } => evaluate_unary(operator, right),
    }
}

fn evaluate_unary(operator: &Token, right: &Expression) -> EvaluationResult<Value> {
    let value = evaluate(right)?;

    match operator.ttype {
        TokenType::Bang => match value {
            Value::Boolean(b) => Ok(Value::Boolean(!b)),
            Value::Number(_) => Ok(Value::Boolean(false)),
            Value::Nill => Ok(Value::Boolean(true)),
            Value::String(_) => Ok(Value::Boolean(false)),
        },
        TokenType::Minus => match value {
            Value::Number(n) => Ok(Value::Number(-n)),
            _ => Err(EvaluationError::new(
                operator.line,
                "Operand must be a number",
            )),
        },
        _ => unreachable!("Invalid unary operator: {:?}", operator.ttype),
    }
}

fn evaluate_binary(
    operator: &Token,
    left: &Expression,
    right: &Expression,
) -> EvaluationResult<Value> {
    let lvalue = evaluate(left)?;
    let rvalue = evaluate(right)?;
    match (&operator.ttype, lvalue, rvalue) {
        // arithmetic
        (TokenType::Minus, Value::Number(a), Value::Number(b)) => Ok(Value::Number(a - b)),
        (TokenType::Plus, Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
        (TokenType::Slash, Value::Number(a), Value::Number(b)) => Ok(Value::Number(a / b)),
        (TokenType::Star, Value::Number(a), Value::Number(b)) => Ok(Value::Number(a * b)),

        // comparison
        (TokenType::Greater, Value::Number(a), Value::Number(b)) => Ok(Value::Boolean(a > b)),
        (TokenType::GreaterEqual, Value::Number(a), Value::Number(b)) => Ok(Value::Boolean(a >= b)),
        (TokenType::Less, Value::Number(a), Value::Number(b)) => Ok(Value::Boolean(a < b)),
        (TokenType::LessEqual, Value::Number(a), Value::Number(b)) => Ok(Value::Boolean(a <= b)),

        // equality
        (TokenType::BangEqual, l, r) => Ok(Value::Boolean(l != r)),
        (TokenType::EqualEqual, l, r) => Ok(Value::Boolean(l == r)),

        // strings
        (TokenType::Plus, Value::String(a), Value::String(b)) => Ok(Value::String(a + &b)),
        (TokenType::Plus, _, _) => Err(EvaluationError::new(
            operator.line,
            "Operands must be two numbers or two strings",
        )),

        _ => Err(EvaluationError::new(
            operator.line,
            "Operands must be numbers",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::TokenLiteral;

    fn dummy_token(ttype: TokenType) -> Token {
        Token {
            ttype,
            lexeme: String::new(),
            literal: TokenLiteral::Null,
            line: 1,
        }
    }

    fn dummy_unary_expression(ttype: TokenType, right: Expression) -> Expression {
        Expression::Unary {
            operator: dummy_token(ttype),
            right: Box::new(right),
        }
    }

    fn dummy_binary_expression(
        left: Expression,
        ttype: TokenType,
        right: Expression,
    ) -> Expression {
        Expression::Binary {
            left: Box::new(left),
            operator: dummy_token(ttype),
            right: Box::new(right),
        }
    }

    #[test]
    fn test_evaluate_literal_true() {
        let expression = Expression::Literal(Literal::Boolean(true));
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn test_evaluate_literal_false() {
        let expression = Expression::Literal(Literal::Boolean(false));
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
    }

    #[test]
    fn test_evaluate_literal_nil() {
        let expression = Expression::Literal(Literal::Nil);
        assert_eq!(evaluate(&expression), Ok(Value::Nill));
    }

    #[test]
    fn test_evaluate_literal_number_integer() {
        let expression = Expression::Literal(Literal::Number(42.0));
        assert_eq!(evaluate(&expression), Ok(Value::Number(42.0)));
    }

    #[test]
    fn test_evaluate_literal_number_float() {
        let expression = Expression::Literal(Literal::Number(42.5));
        assert_eq!(evaluate(&expression), Ok(Value::Number(42.5)));
    }
    #[test]
    fn test_evaluate_literal_string() {
        let expression = Expression::Literal(Literal::String("hello rust".to_string()));
        assert_eq!(
            evaluate(&expression),
            Ok(Value::String("hello rust".to_string()))
        );
    }

    #[test]
    fn test_evaluate_group() {
        let expression = Expression::Group(Box::new(Expression::Literal(Literal::Number(42.5))));
        assert_eq!(evaluate(&expression), Ok(Value::Number(42.5)));
    }

    #[test]
    fn test_evaluate_group_nested() {
        let expression = Expression::Group(Box::new(Expression::Group(Box::new(
            Expression::Literal(Literal::Number(42.5)),
        ))));
        assert_eq!(evaluate(&expression), Ok(Value::Number(42.5)));
    }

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

    #[test]
    fn test_evaluate_binary_star_integer() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(6.0)),
            TokenType::Star,
            Expression::Literal(Literal::Number(7.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(42.0)));
    }

    #[test]
    fn test_evaluate_binary_star_float() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(2.5)),
            TokenType::Star,
            Expression::Literal(Literal::Number(4.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(10.0)));
    }

    #[test]
    fn test_evaluate_binary_slash() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::Slash,
            Expression::Literal(Literal::Number(6.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(7.0)));
    }

    #[test]
    fn test_evaluate_binary_slash_float_result() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(7.0)),
            TokenType::Slash,
            Expression::Literal(Literal::Number(2.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(3.5)));
    }

    #[test]
    fn test_evaluate_binary_chain() {
        let expression = dummy_binary_expression(
            dummy_binary_expression(
                Expression::Literal(Literal::Number(42.0)),
                TokenType::Slash,
                Expression::Literal(Literal::Number(6.0)),
            ),
            TokenType::Star,
            Expression::Literal(Literal::Number(2.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(14.0)));
    }

    #[test]
    fn test_evaluate_binary_group_operand() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::Slash,
            Expression::Group(Box::new(dummy_binary_expression(
                Expression::Literal(Literal::Number(6.0)),
                TokenType::Star,
                Expression::Literal(Literal::Number(2.0)),
            ))),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(3.5)));
    }

    #[test]
    fn test_evaluate_binary_unary_operand() {
        let expression = dummy_binary_expression(
            dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Number(6.0))),
            TokenType::Star,
            Expression::Literal(Literal::Number(7.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(-42.0)));
    }

    #[test]
    fn test_evaluate_binary_propagates_error_left() {
        let expression = dummy_binary_expression(
            dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Nil)),
            TokenType::Star,
            Expression::Literal(Literal::Number(42.0)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_evaluate_binary_propagates_error_right() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::Star,
            dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Nil)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_evaluate_binary_star_boolean() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::Star,
            Expression::Literal(Literal::Boolean(true)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_evaluate_binary_star_string() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::String(String::from("Some string"))),
            TokenType::Star,
            Expression::Literal(Literal::Number(42.0)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_evaluate_binary_star_nil() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Nil),
            TokenType::Star,
            Expression::Literal(Literal::Number(42.0)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_evaluate_binary_slash_boolean() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::Slash,
            Expression::Literal(Literal::Boolean(true)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_evaluate_binary_slash_string() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::String(String::from("Some string"))),
            TokenType::Slash,
            Expression::Literal(Literal::Number(42.0)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_evaluate_binary_slash_nil() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Nil),
            TokenType::Slash,
            Expression::Literal(Literal::Number(42.0)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_evaluate_binary_minus_integer() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(50.0)),
            TokenType::Minus,
            Expression::Literal(Literal::Number(8.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(42.0)));
    }

    #[test]
    fn test_evaluate_binary_minus_float() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(5.5)),
            TokenType::Minus,
            Expression::Literal(Literal::Number(2.25)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(3.25)));
    }

    #[test]
    fn test_evaluate_binary_minus_negative_result() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(8.0)),
            TokenType::Minus,
            Expression::Literal(Literal::Number(50.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(-42.0)));
    }

    #[test]
    fn test_evaluate_binary_minus_boolean() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::Minus,
            Expression::Literal(Literal::Boolean(true)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_evaluate_binary_minus_nil() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Nil),
            TokenType::Minus,
            Expression::Literal(Literal::Number(42.0)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_evaluate_binary_minus_strings() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::String(String::from("StringA"))),
            TokenType::Minus,
            Expression::Literal(Literal::String(String::from("StringB"))),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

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

    #[test]
    fn test_evaluate_binary_plus_integer() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(34.0)),
            TokenType::Plus,
            Expression::Literal(Literal::Number(8.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(42.0)));
    }

    #[test]
    fn test_evaluate_binary_plus_float() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(1.25)),
            TokenType::Plus,
            Expression::Literal(Literal::Number(2.5)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Number(3.75)));
    }

    #[test]
    fn test_evaluate_binary_plus_boolean() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::Plus,
            Expression::Literal(Literal::Boolean(true)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_evaluate_binary_plus_nil() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Nil),
            TokenType::Plus,
            Expression::Literal(Literal::Number(42.0)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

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

    #[test]
    fn test_equal_equal_same_numbers() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::EqualEqual,
            Expression::Literal(Literal::Number(42.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn test_equal_equal_different_numbers() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::EqualEqual,
            Expression::Literal(Literal::Number(8.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
    }

    #[test]
    fn test_equal_equal_same_strings() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::String(String::from("StringA"))),
            TokenType::EqualEqual,
            Expression::Literal(Literal::String(String::from("StringA"))),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn test_equal_equal_different_strings() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::String(String::from("StringA"))),
            TokenType::EqualEqual,
            Expression::Literal(Literal::String(String::from("StringB"))),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
    }

    #[test]
    fn test_equal_equal_same_booleans() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Boolean(true)),
            TokenType::EqualEqual,
            Expression::Literal(Literal::Boolean(true)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn test_equal_equal_different_booleans() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Boolean(true)),
            TokenType::EqualEqual,
            Expression::Literal(Literal::Boolean(false)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
    }

    #[test]
    fn test_equal_equal_nil() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Nil),
            TokenType::EqualEqual,
            Expression::Literal(Literal::Nil),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn test_equal_equal_number_string() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::EqualEqual,
            Expression::Literal(Literal::String(String::from("42"))),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
    }
    #[test]
    fn test_equal_equal_nil_false() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Nil),
            TokenType::EqualEqual,
            Expression::Literal(Literal::Boolean(false)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
    }

    #[test]
    fn test_equal_equal_zero_false() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(0.0)),
            TokenType::EqualEqual,
            Expression::Literal(Literal::Boolean(false)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
    }

    #[test]
    fn test_equal_equal_expression_operand() {
        let expression = dummy_binary_expression(
            dummy_binary_expression(
                Expression::Literal(Literal::Number(6.0)),
                TokenType::Star,
                Expression::Literal(Literal::Number(7.0)),
            ),
            TokenType::EqualEqual,
            Expression::Literal(Literal::Number(42.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn test_equal_equal_propagates_error() {
        let expression = dummy_binary_expression(
            dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Nil)),
            TokenType::EqualEqual,
            Expression::Literal(Literal::Nil),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }

    #[test]
    fn test_bang_equal_same_numbers() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::BangEqual,
            Expression::Literal(Literal::Number(42.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
    }

    #[test]
    fn test_bang_equal_different_numbers() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::BangEqual,
            Expression::Literal(Literal::Number(8.0)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn test_bang_equal_same_strings() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::String(String::from("StringA"))),
            TokenType::BangEqual,
            Expression::Literal(Literal::String(String::from("StringA"))),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
    }

    #[test]
    fn test_bang_equal_different_strings() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::String(String::from("StringA"))),
            TokenType::BangEqual,
            Expression::Literal(Literal::String(String::from("StringB"))),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn test_bang_equal_same_booleans() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Boolean(true)),
            TokenType::BangEqual,
            Expression::Literal(Literal::Boolean(true)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
    }

    #[test]
    fn test_bang_equal_different_booleans() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Boolean(true)),
            TokenType::BangEqual,
            Expression::Literal(Literal::Boolean(false)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn test_bang_equal_nil() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Nil),
            TokenType::BangEqual,
            Expression::Literal(Literal::Nil),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(false)));
    }

    #[test]
    fn test_bang_equal_number_string() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Number(42.0)),
            TokenType::BangEqual,
            Expression::Literal(Literal::String(String::from("42"))),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn test_bang_equal_nil_false() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Nil),
            TokenType::BangEqual,
            Expression::Literal(Literal::Boolean(false)),
        );
        assert_eq!(evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn test_bang_equal_propagates_error() {
        let expression = dummy_binary_expression(
            Expression::Literal(Literal::Nil),
            TokenType::BangEqual,
            dummy_unary_expression(TokenType::Minus, Expression::Literal(Literal::Nil)),
        );
        assert!(matches!(evaluate(&expression), Err(EvaluationError { .. })));
    }
}
