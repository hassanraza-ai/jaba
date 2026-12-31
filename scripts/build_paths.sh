#!/bin/sh
# Compare paths on one host using the two recorded build roots as references.
# All exports and target directories must be fresh. No packages are uploaded.
set -eu
cd "$(dirname "$0")/.."
rev=1bb25f6e9efc878b0d3d170ef87fd7bda5ef561e
index=ee7f18fdf3b9796c986924af9df12deaba2ac914f5873be3602f635200509243
base="$PWD/dist/candidate-rehearsal"
other="$PWD/dist/second-root"
for dir in "$base" "$other"; do
    python3 scripts/candidate.py prepare "$dir" --revision "$rev"
    echo "$index  $dir/source.json" | sha256sum -c -
done
cc --version | head -1
rustc --version
original=${CARGO_HOME:-"$HOME/.cargo"}
alternate="$other/cargo"
# Fetch locked sources into a fresh Cargo home. Keep credentials and unrelated
# entries out of the comparison. Compile offline for every measured build.
for cache in "$original" "$alternate"; do
    (cd "$base/source" && CARGO_HOME="$cache" cargo fetch --locked)
done
build_pair() {
    label=$1
    root=$2
    cache=$3
    (
        cd "$root/source"
        CARGO_HOME="$cache" CARGO_TARGET_DIR="$PWD/target" SOURCE_DATE_EPOCH=0 \
            cargo build --quiet --workspace --release --offline --locked
        python3 - "$label" "$cache" <<'PY'
from hashlib import sha256
from pathlib import Path
import subprocess
import sys
label, cache = sys.argv[1:]
for name in ["jaba", "libjaba_runtime.a"]:
    content = Path("target/release", name).read_bytes()
    print(label, name, sha256(content).hexdigest(),
          "source prefixes", content.count(bytes(Path.cwd())),
          "registry prefixes", content.count(bytes(Path(cache) / "registry")))
out = subprocess.check_output(["target/release/jaba", "wachalawa", "examples/score.jaba"])
assert out.decode() == "حسن — 18\n"
PY
        mv target "$root/$label"
    )
}
build_pair control "$base" "$original"
build_pair source_only "$other" "$original"
build_pair registry_only "$base" "$alternate"
for name in jaba libjaba_runtime.a; do
    for pair in "$other/source_only" "$base/registry_only"; do
        if cmp -s "$base/control/release/$name" "$pair/release/$name"; then
            echo "$name ${pair##*/} identical"
        else
            echo "$name ${pair##*/} differs"
        fi
    done
done
