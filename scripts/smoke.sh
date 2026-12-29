#!/bin/sh
set -eu
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
printf 'int main(void){return 0;}\n' | clang-18 -std=c17 -x c - -o "$d/smoke"
"$d/smoke"
rustc --version
cargo --version
clang-18 --version
ld --version | head -1
cargo test --workspace --locked
