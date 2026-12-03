use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum Literal {
    Boolean(bool),
    Nil,
}
