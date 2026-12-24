use std::num::ParseIntError;

#[derive(Debug)]
enum AppError {
    Parse(ParseIntError),
    Arithmetic,
}

impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        Self::Parse(e)
    }
}

// Runs the closure when it goes out of scope, like `finally`
struct Finally<F: FnMut()>(F);

impl<F: FnMut()> Drop for Finally<F> {
    fn drop(&mut self) {
        (self.0)();
    }
}

// The body of the `try` block: `?` acts like `throw`
fn try_divide(a: &str, b: &str) -> Result<i32, AppError> {
    let a: i32 = a.parse()?;
    let b: i32 = b.parse()?;
    a.checked_div(b).ok_or(AppError::Arithmetic)
}

fn main() {
    for (a, b) in [("10", "2"), ("10", "0"), ("x", "1")] {
        let _finally = Finally(|| println!("finally"));

        match try_divide(a, b) {
            Ok(v) => println!("result: {v}"),
            // These arms act like `catch` clauses
            Err(AppError::Parse(e)) => println!("parse error: {e}"),
            Err(AppError::Arithmetic) => println!("arithmetic error"),
        }
    } // `_finally` is dropped here, at the end of each iteration
}
