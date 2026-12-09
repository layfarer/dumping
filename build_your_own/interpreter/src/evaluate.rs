use crate::environment::Environment;
use crate::expression::{Expression, Literal};
use crate::token::{Token, TokenType};

pub type EvaluationResult<T> = Result<T, EvaluationError>;

#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Boolean(bool),
    Nil,
    Number(f64),
    String(String),
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Boolean(b) => write!(f, "{b}"),
            Self::Nil => f.write_str("nil"),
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

pub fn evaluate(expression: &Expression, env: &mut Environment) -> EvaluationResult<Value> {
    match expression {
        Expression::Assignment {
            identifier,
            expression,
        } => {
            let value = evaluate(expression, env)?;
            env.assign(&identifier.lexeme, value.clone())
                .map_err(|e| EvaluationError::new(identifier.line, e.message))?;
            Ok(value)
        }
        Expression::Binary {
            left,
            operator,
            right,
        } => evaluate_binary(operator, left, right, env),
        Expression::Group(g) => evaluate(g, env),
        Expression::Literal(Literal::Boolean(b)) => Ok(Value::Boolean(*b)),
        Expression::Literal(Literal::Nil) => Ok(Value::Nil),
        Expression::Literal(Literal::Number(n)) => Ok(Value::Number(*n)),
        Expression::Literal(Literal::String(s)) => Ok(Value::String(s.to_owned())),
        Expression::Unary { operator, right } => evaluate_unary(operator, right, env),
        Expression::Variable(var) => env
            .get(&var.lexeme)
            .map_err(|e| EvaluationError::new(var.line, e.message)),
    }
}

fn evaluate_unary(
    operator: &Token,
    right: &Expression,
    env: &mut Environment,
) -> EvaluationResult<Value> {
    let value = evaluate(right, env)?;

    match operator.ttype {
        TokenType::Bang => match value {
            Value::Boolean(b) => Ok(Value::Boolean(!b)),
            Value::Number(_) => Ok(Value::Boolean(false)),
            Value::Nil => Ok(Value::Boolean(true)),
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
    env: &mut Environment,
) -> EvaluationResult<Value> {
    let lvalue = evaluate(left, env)?;
    let rvalue = evaluate(right, env)?;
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
mod tests;
