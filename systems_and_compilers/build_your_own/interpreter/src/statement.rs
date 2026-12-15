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
            let mut local_env = Environment::new_with_parent(std::mem::take(env));
            let result = block
                .iter()
                .try_for_each(|statement| execute(statement, &mut local_env, output));
            *env = local_env
                .restore_parent()
                .expect("Parent environment not presente");
            result?;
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
