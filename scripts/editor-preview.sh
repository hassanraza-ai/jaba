#!/usr/bin/env bash
# Build an offline test archive from a clean Ubuntu 24.04 x86-64 checkout.
# No publication, release tag, sign-in or marketplace access.
set -eu
cd "$(dirname "$0")/.."
test "$(uname -m)" = x86_64 && test "$(uname -s)" = Linux || exit 2
if [ -n "${JABA_REVISION:-}" ]; then
    revision=$JABA_REVISION
    [[ "$revision" =~ ^[a-f0-9]{40}$ ]] || exit 2
else
    test -z "$(git status --porcelain)" || { echo "Use a clean checkout" >&2; exit 2; }
    revision=$(git rev-parse HEAD)
fi
mkdir -p dist
archive="$PWD/dist/jaba-editor-preview-${revision:0:7}-ubuntu-x86_64.tar.gz"
test ! -e "$archive" || { echo "Archive already exists" >&2; exit 2; }
stage=$(mktemp -d)
trap 'rm -r "$stage"' EXIT
root="$stage/jaba-editor-preview"
mkdir -p "$root/bin" "$root/lib" "$root/share/jaba" "$root/include"
cargo build --workspace --release --locked --offline
build="${CARGO_TARGET_DIR:-target}/release"
cp "$build/jaba" "$root/bin/"
cp "$build/libjaba_runtime.a" "$root/lib/"
cp crates/codegen/src/runtime.h "$root/include/"
cp crates/input/src/words.txt "$root/share/jaba/"
cp examples/score.jaba "$root/salam.jaba"
printf '%s\n' "$revision" > "$root/REVISION"
python3 scripts/notices.py "$root/notices"
python3 scripts/editor_assets.py --check --cli "$root/bin/jaba"
python3 tests/editor-contract.py "$root/bin/jaba"
python3 tests/lsp.py "$root/bin/jaba"
python3 tests/editor-cancellation.py "$root/bin/jaba"
node tests/debug-adapter.js "$root/bin/jaba"
node tests/debug-adapter.js "$root/bin/jaba" --project
node tests/editor-stop.js "$root/bin/jaba"
test "$("$root/bin/jaba" wachalawa "$root/salam.jaba")" = 'حسن — 18'
if [ -n "${JABA_VSIX:-}" ]; then
    cp "$JABA_VSIX" "$root/jaba-pashto.vsix"
else
    (cd editors/vscode && vsce package --skip-license -o "$root/jaba-pashto.vsix")
fi
python3 -m zipfile -t "$root/jaba-pashto.vsix"
cat >"$root/START.txt" <<'GUIDE'
Jaba editor development preview for Ubuntu 24.04 x86-64
Install clang-18 and build-essential. In the extracted folder run

  sha256sum -c SHA256SUMS
  export PATH="$PWD/bin:$PATH"
  jaba wachalawa salam.jaba

Expect حسن — 18. Keep bin, lib, include and share together.
Install the VSIX in VS Code or VSCodium and set the jaba.compilerPath
user setting to the absolute path of bin/jaba. Open your trusted folder,
then restart the language server. Try Jaba: Typing guide.
Uninstall the extension and remove the setting to return to your previous setup.
This unsigned development build uses the revision recorded in REVISION.
GUIDE
(cd "$root" && sha256sum bin/jaba lib/libjaba_runtime.a jaba-pashto.vsix > SHA256SUMS)
tar -C "$stage" -czf "$archive" jaba-editor-preview
sha256sum "$archive"
