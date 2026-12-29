#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cli=$(realpath "${1:-target/release/jaba}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for flags in '' '--release'; do
    (cd tests/device && "$cli" jor kra $flags -o "$work/device")
    (cd examples/window && "$cli" jor kra $flags -o "$work/window")
    xvfb-run -a python3 tests/devices.py "$work/device" "$work/window"
done
