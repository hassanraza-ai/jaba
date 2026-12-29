#!/usr/bin/env bash
# Run with a graphical display or xvfb-run, jaba on PATH and a local VSIX.
set -eu
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'sleep 1; rm -rf "$work"' EXIT
unzip -q "${1:-dist/jaba.vsix}" -d "$work/pkg"
mkdir "$work/lesson"
printf 'نوم="حسن"\nوليکه(نام)\n' > "$work/lesson/زده کړه.jaba"
jaba wagora "$work/lesson/زده کړه.jaba" 2>"$work/diagnostic" && exit 1
grep -q J1001 "$work/diagnostic"
"${CODE_BIN:-code}" --disable-gpu --disable-updates --disable-telemetry --disable-extensions --disable-workspace-trust \
  --user-data-dir="$work/profile" --extensions-dir="$work/extensions" \
  --extensionDevelopmentPath="$work/pkg/extension" \
  --extensionTestsPath="$PWD/tests/editor.js" "$work/lesson" "${@:2}"
