use std::collections::HashMap;

use crate::evaluate::Value;

pub type EnvironmentResult<T> = Result<T, EnvironmentError>;

#[derive(Debug, Default)]
pub struct Environment {
    parent: Option<Box<Self>>,
    values: HashMap<String, Value>,
}

impl Environment {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_with_parent(parent: Self) -> Self {
        Self {
            parent: Some(Box::new(parent)),
            values: HashMap::new(),
        }
    }

    pub fn restore_parent(self) -> Option<Self> {
        self.parent.map(|p| *p)
    }

    pub fn get(&self, name: &str) -> EnvironmentResult<Value> {
        match (self.values.get(name), &self.parent) {
            (Some(value), _) => Ok(value.clone()),
            (None, Some(parent)) => parent.get(name),
            (None, None) => Err(undefined(name)),
        }
    }

    pub fn define(&mut self, name: String, value: Value) {
        self.values.insert(name, value);
    }

    pub fn assign(&mut self, name: &str, value: Value) -> EnvironmentResult<()> {
        match (self.values.get_mut(name), &mut self.parent) {
            (Some(current), _) => {
                *current = value;
                Ok(())
            }
            (None, Some(parent)) => parent.assign(name, value),
            (None, None) => Err(undefined(name)),
        }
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

fn undefined(name: &str) -> EnvironmentError {
    EnvironmentError {
        message: format!("Undefined variable: {name}"),
    }
}

#[cfg(test)]
mod test;
