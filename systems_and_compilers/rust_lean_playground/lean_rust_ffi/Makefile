# Build the Rust static library first, then the Lean executable that links it.

.PHONY: all rust lean run test clean

all: lean

rust:
	cd rust && cargo build --release

lean: rust
	cd lean && lake build

run: lean
	lean/.lake/build/bin/ffi

test: rust
	cd rust && cargo test
	$(MAKE) run

clean:
	cd rust && cargo clean
	cd lean && lake clean
