#!/bin/sh
# Ubuntu x86-64. Keep a private copy of the instrumented archive and restore
# the default workspace build before running the comparison.
set -eu
cd "$(dirname "$0")/.."
dir="${CARGO_TARGET_DIR:-target}/release"
cargo build --workspace --release --offline --locked
pair=$(mktemp -d "$dir/.metrics-XXXXXXXX")
restore() {
    rm -f "$pair/jaba" "$pair/libjaba_runtime.a"
    rmdir "$pair"
    cargo build --workspace --release --locked --offline
}
trap restore EXIT
ln "$dir/jaba" "$pair/jaba"
cargo build -p jaba-runtime --features slot-metrics --release --offline --locked
ln "$dir/libjaba_runtime.a" "$pair/libjaba_runtime.a"
cargo build --workspace --release --locked --offline
python3 tests/slot_metrics.py "$dir/jaba" "$pair/jaba" "$@"
