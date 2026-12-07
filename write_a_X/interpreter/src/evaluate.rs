use crate::expression::{Expression, Literal};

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
        Expression::Group(g) => evaluate(g),
        Expression::Literal(Literal::Boolean(b)) => Ok(Value::Boolean(*b)),
        Expression::Literal(Literal::Nil) => Ok(Value::Nill),
        Expression::Literal(Literal::Number(n)) => Ok(Value::Number(*n)),
        Expression::Literal(Literal::String(s)) => Ok(Value::String(s.to_owned())),
        _ => Err(EvaluationError::new(1, expression.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
