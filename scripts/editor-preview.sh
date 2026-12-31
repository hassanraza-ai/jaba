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
# Include only reviewed recipes and samples. Do not copy arbitrary workspace files.
for file in editors/emacs/jaba-mode.el editors/helix/languages.toml editors/neovim/jaba.lua \
    editors/vim/{ftplugin,syntax,ftdetect}/jaba.vim editors/sublime/{Jaba.sublime-syntax,LSP.sublime-settings} \
    scripts/editor_doctor.py tests/editor-input.jaba \
    examples/school/{jaba.toml,src/main.jaba,src/حساب.jaba,tests/score.jaba,tests/score.stdout}; do
    install -D -m 644 "$file" "$root/$file"
done
cp crates/input/src/{examples,glosses}.txt "$root/share/jaba/"
python3 scripts/editor_doctor.py "$root/examples/school/src" --compiler "$root/bin/jaba"
(cd "$root/examples/school" && "$root/bin/jaba" wagora)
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
python3 - "$root/jaba-pashto.vsix" <<'PY'
from pathlib import Path
from zipfile import ZipFile
import sys

with ZipFile(sys.argv[1]) as bundle:
    for path in Path("editors/vscode").iterdir():
        if path.suffix in {".js", ".json"} and path.name != "package-lock.json":
            if bundle.read("extension/" + path.name) != path.read_bytes():
                raise SystemExit(f"VSIX differs from checkout at {path}")
PY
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
Other clients can use the individual files under editors. Merge only the
settings you need into your own configuration. Keep the compiler on PATH.
  Neovim 0.11     :luafile editors/neovim/jaba.lua before opening the program
  Helix           Merge editors/helix/languages.toml into your languages.toml
  Emacs 29+       M-x load-file editors/emacs/jaba-mode.el then M-x eglot
  Vim             :set runtimepath^=editors/vim then :filetype plugin on
  Sublime Text    Experimental syntax and LSP settings under editors/sublime

Try tests/editor-input.jaba with your editor. It prints a greeting and 19.
To check your setup, run python3 scripts/editor_doctor.py examples/school/src
To try imports, open examples/school as a folder. Run jaba wachalawa there.
You should see 18 and 20. Source scripts are UTF-8. No sign-in is needed.

Uninstall the extension and remove the setting to return to your previous setup.
For other editors, remove the copied settings or plugin load command.
This unsigned development build uses the revision recorded in REVISION.
GUIDE
(cd "$root" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
tar -C "$stage" -czf "$archive" jaba-editor-preview
sha256sum "$archive"
