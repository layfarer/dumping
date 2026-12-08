use crate::environment::Environment;
use crate::evaluate::{EvaluationResult, Value, evaluate};
use crate::expression::Expression;

#[derive(Debug, PartialEq)]
pub enum Statement {
    Block(Vec<Self>),
    Expression(Expression),
    Print(Expression),
    Var(String, Expression),
}

pub fn execute(
    statement: &Statement,
    env: &mut Environment,
    output: &mut impl FnMut(Value),
) -> EvaluationResult<()> {
    match statement {
        Statement::Block(block) => {
            let mut local_env = Environment::new();
            for statement in block.iter() {
                execute(statement, &mut local_env, output)?;
            }
        }
        Statement::Expression(expression) => {
            evaluate(expression, env)?;
        }
        Statement::Print(expression) => output(evaluate(expression, env)?),
        Statement::Var(var, expression) => {
            let value = evaluate(expression, env)?;
            env.define(var.clone(), value);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
