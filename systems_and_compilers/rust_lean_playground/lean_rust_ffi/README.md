# Lean + Rust FFI

Lean compiles arithmetic expressions to bytecode using a compiler that is proven correct.
Rust runs the bytecode. Lean then checks that the Rust result matches its own model.

## Layout

| Path | Role |
|------|------|
| `rust/src/lib.rs` | Stack VM exposed as `rvm_run` over a C ABI. Built as a static library. |
| `lean/shim.c` | C shim that converts a Lean `ByteArray` to a raw pointer and the result to `Option Int`. |
| `lean/Ffi.lean` | `@[extern]` binding, bytecode encoder and the overflow-checked Lean model. |
| `lean/Compiler.lean` | Expression compiler with its correctness proof. |
| `lean/Main.lean` | Differential test of the Rust VM against the Lean model. |
| `lean/lakefile.lean` | Builds the shim and links the Rust static library. |

## Data flow

```
Expr (Lean) -> compile -> encode -> ByteArray -> shim.c -> rvm_run (Rust) -> Option Int
```

## Usage

```
make          # Build Rust, then Lean.
make run      # Run the differential test.
make test     # Run cargo test, then the differential test.
```

## Notes

- The Lean toolchain is pinned in `lean/lean-toolchain`. Elan installs it on first build.
- Only plain integers and pointers cross into Rust. Lean objects never leave the shim.
- The extern function is borrowed (`@&`), so the shim must not free the `ByteArray`.
- Rust uses `panic = "abort"` so the static library has no unwinding symbols.

## Ideas for extension

1. Call Lean from Rust by marking Lean functions with `@[export]` and linking the Lean runtime.
2. Return richer errors by making the shim build a Lean `Except` value.
3. Prove that the Lean model `evalChecked` agrees with `eval` whenever no overflow occurs.
