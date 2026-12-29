#!/bin/sh
# Build a local candidate. Do not upload, sign or tag anything.
set -eu
cd "$(dirname "$0")/.."
test -s dist/site/index.html || { echo "Run mkdocs build --strict first" >&2; exit 1; }
revision=${JABA_REVISION:-$(git rev-parse HEAD)}
if [ -z "${JABA_REVISION:-}" ]; then
    test -z "$(git status --porcelain)" || { echo "Clean checkout required" >&2; exit 1; }
fi
name=jaba-0.6.0-dev-linux-x86_64
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
root="$stage/$name"
mkdir -p "$root/bin" "$root/lib" "$root/include" "$root/share/jaba"
cargo build --workspace --release --locked --offline
build=${CARGO_TARGET_DIR:-target}/release
cp "$build/jaba" "$root/bin/"
cp "$build/libjaba_runtime.a" "$root/lib/"
cp crates/codegen/src/runtime.h "$root/include/"
cp crates/input/src/words.txt "$root/share/jaba/"
"$build/jaba" kitabtoon > "$root/share/jaba/catalog.txt"
cp -R examples "$root/"
cp -R dist/site "$root/guide"
cp Cargo.lock "$root/"
python3 scripts/notices.py "$root/notices"
{
    "$root/bin/jaba" --version
    echo "$revision"
    rustc --version
    cargo --version
    clang-18 --version
    ld --version | head -1
    getconf GNU_LIBC_VERSION
    uname -m
    sha256sum Cargo.lock
} > "$root/BUILD.txt"
chmod -R u+rwX,go+rX "$root"
tar --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -C "$stage" -czf "dist/$name.tar.gz" "$name"
cd dist
sha256sum "$name.tar.gz" | tee "$name.tar.gz.sha256"
