#!/usr/bin/env bash
# Isolated profile. Never touch an existing user's installed extensions.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
# Use the packaged Node CLI for installation. The GUI executable is
# appropriate only for launching the extension host in editor-test.sh.
cli="$(dirname "$CODE_BIN")/bin/$(basename "$CODE_BIN")"
test -x "$cli"
mkdir -p "$work/profile/User"
settings="$work/profile/User/settings.json"
printf '%s\n' '{"editor.fontSize":21,"editor.tabSize":4,"files.autoSave":"off"}' > "$work/expected"
cp "$work/expected" "$settings"
client() {
  "$cli" --no-sandbox --disable-telemetry --disable-updates \
    --user-data-dir="$work/profile" --extensions-dir="$work/extensions" "$@"
  cmp "$work/expected" "$settings"
}
vsix=$(realpath "$1")
if [ -n "${2:-}" ]; then
  client --install-extension "$(realpath "$2")"
  client --list-extensions --show-versions | grep -ixF 'hassanraza-ai.jaba-pashto@0.6.0'
fi
client --install-extension "$vsix"
expected=$(python3 -c 'import json; print(json.load(open("editors/vscode/package.json"))["version"])')
client --list-extensions --show-versions | grep -ixF "hassanraza-ai.jaba-pashto@$expected"
client --install-extension "$vsix" --force
client --uninstall-extension hassanraza-ai.jaba-pashto
client --list-extensions > "$work/after"
if grep -qi '^hassanraza-ai.jaba-pashto$' "$work/after"; then exit 1; fi
