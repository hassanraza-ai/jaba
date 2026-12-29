#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
name=jaba-0.6.0-dev-linux-x86_64
(cd dist && sha256sum -c "$name.tar.gz.sha256")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -C "$work" -xzf "dist/$name.tar.gz"
root="$work/$name"
cli="$root/bin/jaba"
cat "$root/BUILD.txt"
"$cli" kitabtoon > "$work/catalog.txt"
cmp "$work/catalog.txt" "$root/share/jaba/catalog.txt"
cp -R "$root/examples/chart" "$work/chart"
(cd "$work/chart" && "$cli" jor kra --release -o report && env -i JABA_FONTS=/missing ./report > summary.txt && grep -q "ټول — 39" summary.txt && grep -q JABA_FONTS summary.txt)
# Test only the packaged project and compiler in a fresh user environment.
mkdir "$work/home"
(
    cd "$root/examples/school"
    export HOME="$work/home" PATH=/usr/bin:/bin
    unset JABA_CACHE JABA_REGISTRY JABA_TOKEN DISPLAY
    "$cli" taza_ka --offline
    "$cli" wagora --offline --locked
    "$cli" singar_ka --check
    "$cli" kara_ka
    "$cli" wazmoya --locked --offline
    "$cli" sanaduna
    grep -q 'جمع(' jaba-api/index.html
    "$cli" jor kra --locked --offline --release -o "$work/app"
    env -i "$work/app" > "$work/result"
    cmp tests/score.stdout "$work/result"
)
echo "Packaged project walkthrough passed"
python3 tests/cli.py "$cli"
python3 tests/projects.py "$cli"
python3 tests/modules.py "$cli"
python3 tests/packages.py "$cli"
python3 tests/tools.py "$cli"
python3 tests/terminal.py "$cli"
python3 tests/repl.py "$cli"
python3 tests/migrate.py "$cli"
timeout 40 python3 tests/lsp.py "$cli"
python3 tests/outcomes.py "$cli"
python3 tests/report.py "$cli"
python3 tests/standard.py "$cli"
python3 tests/containers.py "$cli"
python3 tests/interop.py "$cli"
python3 tests/python_bridge.py "$cli"
python3 tests/systems.py "$cli"
python3 tests/storage.py "$cli"
python3 tests/network.py "$cli"
python3 tests/classroom.py "$cli"
python3 tests/quality.py "$cli"
python3 tests/media.py "$cli"
python3 tests/tasks.py "$cli"
python3 tests/channels.py "$cli"
python3 tests/locks.py "$cli"
python3 tests/precision.py "$cli"
python3 tests/guide.py "$cli" "$root/guide"
python3 tests/native.py "$cli" --memory
"$cli" jor kra "$root/examples/score.jaba" -o "$work/score" --release
ldd "$work/score"
nm --defined-only "$work/score" > "$work/symbols"
if grep -q sqlite3_ "$work/symbols"; then echo "Unneeded SQLite linkage"; exit 1; fi
test "$(env -i "$work/score")" = "حسن — 18"
echo "Candidate walkthrough passed"
