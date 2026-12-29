#!/bin/sh
# Isolated research checks for x86-64 Ubuntu 24.04. See plan/evaluations.md.
set -eu
cd "$(dirname "$0")/.."
unset CARGO_TARGET_DIR
cargo build --workspace --release --locked
base=evaluation/backends
cargo build --manifest-path "$base/Cargo.toml" --release --locked --target-dir "$base/target"
cli=target/release/jaba
python3 "$base/study.py" "$cli"
python3 "$base/incremental.py" "$cli"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
"$base/target/release/jaba-backend-study" llvm "$base/portable.jaba" "$work/portable.ll"
clang-18 --target=aarch64-linux-android24 -O2 -Wno-override-module -c "$work/portable.ll" -o "$work/android.o"
clang-18 --target=thumbv7em-none-eabi -mthumb -mcpu=cortex-m4 -O2 -Wno-override-module -c "$work/portable.ll" -o "$work/embedded.o"
python3 "$base/targets.py" "$work"
python3 evaluation/bootstrap/compare.py "$cli"
