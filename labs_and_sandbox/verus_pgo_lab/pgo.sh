#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

# Share of Add instructions per 1000 (try MIX=800 and MIX=970 too)
MIX=${MIX:-997}

HOST=$(rustc -vV | sed -n 's/^host: //p')
PROFDATA="$(rustc --print sysroot)/lib/rustlib/$HOST/bin/llvm-profdata"
DATA="$PWD/target/pgo-data"
rm -rf "$DATA"

echo "== 1. Verify"
cargo verus verify

echo "== 2. Baseline"
cargo build --release
./target/release/verus-pgo 7 "$MIX"

echo "== 3. Instrumented build and training run"
# --target keeps RUSTFLAGS away from build scripts and proc macros
RUSTFLAGS="-Cprofile-generate=$DATA" \
    cargo build --release --target "$HOST" --target-dir target/pgo-gen
./target/pgo-gen/"$HOST"/release/verus-pgo 42 "$MIX"

echo "== 4. Merge profiles"
"$PROFDATA" merge -o "$DATA/merged.profdata" "$DATA"

echo "== 5. Optimized build"
RUSTFLAGS="-Cprofile-use=$DATA/merged.profdata" \
    cargo build --release --target "$HOST" --target-dir target/pgo-use
# Seed 7 differs from the training seed on purpose
./target/pgo-use/"$HOST"/release/verus-pgo 7 "$MIX"
