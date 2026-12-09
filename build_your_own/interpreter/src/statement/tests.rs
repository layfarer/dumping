mod block;
mod expression;
mod print;
mod var;

use crate::environment::Environment;
use crate::evaluate::{EvaluationResult, Value};
use crate::statement::{Statement, execute};

pub(super) fn run_execute(
    statement: &Statement,
    env: &mut Environment,
) -> (EvaluationResult<()>, Vec<Value>) {
    let mut output = Vec::new();
    let result = execute(statement, env, &mut |v| output.push(v));
    (result, output)
}
