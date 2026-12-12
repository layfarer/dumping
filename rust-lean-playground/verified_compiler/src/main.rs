//! Expression compiler targeting a stack VM
//! The design mirrors lean/Compiler.lean one to one
//! The only differemce is the number type.
//! Rust uses i64 with checked arithmetic, while Lean uses unbound Int.

/// Source-level expression tree
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(i64),
    Add(Box<Self>, Box<Self>),
    Mul(Box<Self>, Box<Self>),
}

/// Stack VM instruction
#[derive(Debug, Clone, PartialEq)]
pub enum Instr {
    Push(i64),
    Add,
    Mul,
}

/// Reference semantics of an expression
/// Return `None` on arithmetic overflow
pub fn eval(e: &Expr) -> Option<i64> {
    match e {
        Expr::Num(n) => Some(*n),
        Expr::Add(a, b) => eval(a)?.checked_add(eval(b)?),
        Expr::Mul(a, b) => eval(a)?.checked_mul(eval(b)?),
    }
}

/// Compile an expression to postfix bytecode
/// For a binary node the output is the left code, then the right code, then the operator
pub fn compile(e: &Expr) -> Vec<Instr> {
    // Append the code of `e` to `out`
    fn go(e: &Expr, out: &mut Vec<Instr>) {
        match e {
            Expr::Num(n) => out.push(Instr::Push(*n)),
            Expr::Add(a, b) => {
                go(a, out);
                go(b, out);
                out.push(Instr::Add);
            }
            Expr::Mul(a, b) => {
                go(a, out);
                go(b, out);
                out.push(Instr::Mul);
            }
        }
    }
    let mut out = Vec::new();
    go(e, &mut out);
    out
}

/// Run a program on an empty stack.
/// Return `None` on stack underflow, on overflow, or if the final stack does not hold exactly one value
pub fn run(prog: &[Instr]) -> Option<i64> {
    let mut st: Vec<i64> = Vec::new();
    for i in prog {
        match i {
            Instr::Push(n) => st.push(*n),
            Instr::Add => {
                let a = st.pop()?;
                let b = st.pop()?;
                st.push(b.checked_add(a)?);
            }
            Instr::Mul => {
                let a = st.pop()?;
                let b = st.pop()?;
                st.push(b.checked_mul(a)?);
            }
        }
    }
    if st.len() == 1 { st.pop() } else { None }
}

/// Recursive descent parser for the grammar below
///     expr = term ('+' term)*
///     term = atom ('*' atom)*
///     atom = number | '(' expr ')'
struct Parser {
    s: Vec<char>,
    pos: usize,
}

impl Parser {
    // Skip whitespace and return the next character without consuming it
    fn peek(&mut self) -> Option<char> {
        while self.pos < self.s.len() && self.s[self.pos].is_whitespace() {
            self.pos += 1;
        }
        self.s.get(self.pos).copied()
    }

    // Parse a sum of terms. Addition is left associative
    fn expr(&mut self) -> Result<Expr, String> {
        let mut l = self.term()?;
        while self.peek() == Some('+') {
            self.pos += 1;
            l = Expr::Add(Box::new(l), Box::new(self.term()?));
        }
        Ok(l)
    }

    // Parse a product of atoms. Multiplication binds tighter than addition
    fn term(&mut self) -> Result<Expr, String> {
        let mut l = self.atom()?;
        while self.peek() == Some('*') {
            self.pos += 1;
            l = Expr::Mul(Box::new(l), Box::new(self.atom()?));
        }
        Ok(l)
    }

    // Parse a number literal or a parenthesized expression
    fn atom(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some('(') => {
                self.pos += 1;
                let e = self.expr()?;
                if self.peek() != Some(')') {
                    return Err("missing closing parenthesis".into());
                }
                self.pos += 1;
                Ok(e)
            }
            Some(c) if c.is_ascii_digit() => {
                let start = self.pos;
                while self.pos < self.s.len() && self.s[self.pos].is_ascii_digit() {
                    self.pos += 1;
                }
                let t: String = self.s[start..self.pos].iter().collect();
                t.parse()
                    .map(Expr::Num)
                    .map_err(|_| "number out of range".into())
            }
            other => Err(format!("unexpected character: {other:?}")),
        }
    }
}

/// Parse source text into an expression tree
pub fn parse(src: &str) -> Result<Expr, String> {
    let mut p = Parser {
        s: src.chars().collect(),
        pos: 0,
    };
    let e = p.expr()?;
    if p.peek().is_some() {
        return Err("Trailing output".into());
    }
    Ok(e)
}

fn main() {
    let src = std::env::args().nth(1).unwrap_or_else(|| "2 + 3 * (4 + 5)".into());
    match parse(&src) {
        Ok(e) => {
            let prog = compile(&e);
            println!("AST       : {:?}", e);
            println!("Bytecode  : {:?}", prog);
            println!("eval      : {:?}", eval(&e));
            println!("vm        : {:?}", run(&prog));
        }
        Err(msg) => eprint!("Error: {msg}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 33
        }
    }

    // Generates a random expression tree up to the given depth.
    fn expr_gen(r: &mut Rng, depth: u32) -> Expr {
        if depth == 0 || r.next().is_multiple_of(4) {
            return Expr::Num((r.next() % 1000) as i64);
        }
        let (a, b) = (Box::new(expr_gen(r, depth - 1)), Box::new(expr_gen(r, depth - 1)));
        if r.next().is_multiple_of(2) {
            Expr::Add(a, b)
        } else {
            Expr::Mul(a, b)
        }
    }

    // Randomized counterpart of the Lean theorem `compile_correct`.
    // Running the compiled code must agree with the reference semantics.
    #[test]
    fn compiler_matches_semantics() {
        let mut r = Rng(42);
        for _ in 0..10_000 {
            let e = expr_gen(&mut r, 8);
            assert_eq!(run(&compile(&e)), eval(&e), "mismatch for {:?}", e);
        }
    }

    // Multiplication must bind tighter than addition.
    #[test]
    fn parse_precedence() {
        let e = parse("2 + 3 * (4 + 5)").unwrap();
        assert_eq!(eval(&e), Some(29));
    }

    // Both the semantics and the VM must report overflow as None.
    #[test]
    fn overflow_is_none() {
        let e = parse("9223372036854775807 + 1").unwrap();
        assert_eq!(eval(&e), None);
        assert_eq!(run(&compile(&e)), None);
    }
}
