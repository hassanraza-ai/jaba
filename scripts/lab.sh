#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cli=$(realpath "${1:-target/release/jaba}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for flags in '' '--release'; do
    (cd examples/lab && "$cli" jor kra $flags -o "$work/lab")
    python3 tests/lab.py "$work/lab"
done
