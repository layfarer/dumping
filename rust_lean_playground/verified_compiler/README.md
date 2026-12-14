# Verified Expression Compiler (Rust + Lean 4)

A small compiler from arithmetic expressions to a stack VM.
The Lean side proves the compiler correct. The Rust side is the executable implementation.

| Part                 | Role                                                              |
| -------------------- | ----------------------------------------------------------------- |
| `lean/Compiler.lean` | Specification and proof of `exec (compile e) [] = some [eval e]`. |
| `src/main.rs`        | Parser, compiler, VM and CLI.                                     |

## Usage

```
cargo run

# custom expression
cargo run -- "2 + 3 * (4 + 5)"

cargo nextest run -- --nocapture
```

```
# check proofs (theorems are verified at build time).
lake build

# run #eval lines and print their output
lake env lean Compiler.lean
```

## Gap between Lean and Rust

Lean proves the theorem over unbounded `Int`. Rust uses `i64` with `checked_*` operations, so overflow yields `None`.
The randomized test in `src/main.rs` checks that the Rust implementation agrees with its own reference semantics.

## Ideas for extension

1. Add `sub`, variables, `let` and `if`, then extend the theorem accordingly.
2. Generate test vectors from Lean as JSON and consume them in Rust for differential testing.
3. Prove the theorem over `Int64` with overflow checks, matching Rust exactly.
4. Switch the VM to a register machine and prove the two VMs equivalent.
