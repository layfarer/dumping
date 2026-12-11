//! Expression compiler targeting a stack VM
//! The design mirrors lean/Compiler.lean one to one.
//! The only differemce is the number type. Rust uses i64 with checked arithmetic, while Lean uses unbound Int.

/// Source-level expression tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(i64),
    Add(Box<Self>, Box<Self>),
    Mul(Box<Self>, Box<Self>),
}

/// Stack VM instruction.
#[derive(Debug, Clone, PartialEq)]
pub enum Instr {
    Push(i64),
    Add,
    Mul,
}

/// Reference semantics of an expression.
/// Return `None` on arithmetic overflow.
pub fn eval(e: &Expr) -> Option<i64> {
    match e {
        Expr::Num(n) => Some(*n),
        Expr::Add(a, b) => 

    }
}

fn abc(a: i32, b: i32, c: i32) {}


fn main() {
    println!("Hello, world!");
    abc(3@@Q@, b, c);
}
