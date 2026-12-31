#!/bin/sh
# Rehearse a local package. No uploads, installs, tags, signatures or releases.
set -eu
cd "$(dirname "$0")/.."
name=jaba-0.6.0-linux-x86_64
(cd dist && sha256sum -c "$name.tar.gz.sha256")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -C "$work" -xzf "dist/$name.tar.gz"
root="$work/$name"
cli="$root/bin/jaba"
runtime="$root/lib/libjaba_runtime.a"
build=${CARGO_TARGET_DIR:-target}/release
cmp "$cli" "$build/jaba"
cmp "$runtime" "$build/libjaba_runtime.a"
cat "$root/BUILD.txt"
sha256sum "$cli" "$runtime"
# review.sh exercises the packaged ownership corpus, native failures, interop,
# task, lock, channel, project, guide and Valgrind checks.
scripts/review.sh
node tests/debug-adapter.js "$cli"
node tests/debug-adapter.js "$cli" --project
node tests/editor-stop.js "$cli"
python3 tests/spec_contract.py "$cli"
python3 tests/sanitizers.py "$cli"
timeout 300 python3 tests/schedules.py "$cli"
timeout 300 python3 tests/differential.py "$cli"
# The session fixture copies siblings to simulate a runtime replacement.
mkdir "$work/plain" "$work/counters"
cp "$cli" "$runtime" "$work/plain/"
timeout 300 python3 tests/incremental.py "$work/plain/jaba"
# Keep counter instrumentation out of the baseline archive and target directory.
cp "$cli" "$work/counters/"
CARGO_TARGET_DIR="$work/instrumented" cargo build -p jaba-runtime \
    --features slot-metrics --release --locked --offline
cp "$work/instrumented/release/libjaba_runtime.a" "$work/counters/"
python3 tests/slot_metrics.py "$cli" "$work/counters/jaba" --samples "$work/slots.json"
scripts/benchmark.sh "$cli"
python3 benchmarks/run.py "$cli" --samples "$work/requests.json"
python3 benchmarks/table.py "$work/requests.json"
# Retain samples in the run log without attaching the package.
python3 - "$work" <<'PY'
import json
from pathlib import Path
import sys
for name in ["slots", "requests"]:
    data = json.loads((Path(sys.argv[1]) / f"{name}.json").read_text())
    print("JABA_SAMPLE", name, json.dumps(data, separators=(",", ":")))
PY
echo "Packaged reliability and timing rehearsal passed"
