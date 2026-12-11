#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"
cargo build --release --quiet
for bin in target/release/c[0-9][0-9]_*; do
  [ -x "$bin" ] && [ -f "$bin" ] || continue
  echo "################ $(basename "$bin") ################"
  "$bin"
done
