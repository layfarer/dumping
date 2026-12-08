use std::collections::HashMap;

use crate::evaluate::Value;

pub type EnvironmentResult<T> = Result<T, EnvironmentError>;

#[derive(Debug, Default)]
pub struct Environment {
    values: HashMap<String, Value>,
}

impl Environment {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, name: &str) -> EnvironmentResult<Value> {
        self.values
            .get(name)
            .cloned()
            .ok_or_else(|| EnvironmentError {
                message: format!("Undefined variable: {name}"),
            })
    }

    pub fn define(&mut self, name: String, value: Value) {
        self.values.insert(name, value);
    }

    pub fn assign(&mut self, name: &str, value: Value) -> EnvironmentResult<()> {
        let current = self.values.get_mut(name).ok_or_else(|| EnvironmentError {
            message: format!("Undefined variable: {name}"),
        })?;
        *current = value;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct EnvironmentError {
    pub message: String,
}

impl std::fmt::Display for EnvironmentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

#[cfg(test)]
mod test;
