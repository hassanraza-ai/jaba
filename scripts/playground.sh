#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target/playground"
export RUSTFLAGS="-C link-arg=--max-memory=67108864 -C link-arg=-zstack-size=4194304"
cargo build --manifest-path playground/engine/Cargo.toml --target wasm32-unknown-unknown --locked --offline --release
mkdir -p dist/playground
cp -R playground/site/. dist/playground/
cp "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/jaba_playground.wasm" dist/playground/jaba.wasm
python3 - <<'PY'
import json
from pathlib import Path
samples = {n: Path(f"examples/{n}.jaba").read_text() for n in ("score","salam","marks","loops")}
Path("dist/playground/examples.json").write_text(json.dumps(samples,ensure_ascii=False))
PY
