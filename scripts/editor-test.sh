#!/usr/bin/env bash
# Run with a graphical display or xvfb-run, jaba on PATH and a local VSIX.
set -eu
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'sleep 1; rm -rf "$work"' EXIT
unzip -q "${1:-dist/jaba.vsix}" -d "$work/pkg"
mkdir -p "$work/lesson/.vscode" "$work/profile/User"
# Use only the disposable profile. Exercise assistive settings on a real host.
printf '%s' '{"workbench.colorTheme":"Default High Contrast","editor.fontSize":26,"editor.accessibilitySupport":"on"}' > "$work/profile/User/settings.json"
cp -R examples/school "$work/lesson/زده کړه"
# A workspace cannot choose the binary. The user PATH must still win.
printf '{"jaba.compilerPath":"/missing/workspace-override"}' > "$work/lesson/.vscode/settings.json"
printf 'نوم="حسن"\nوليکه(نام)\n' > "$work/lesson/زده کړه.jaba"
jaba wagora "$work/lesson/زده کړه.jaba" 2>"$work/diagnostic" && exit 1
grep -q J1001 "$work/diagnostic"
export JABA_TEST_CLI=$(realpath "$(command -v jaba)")
export JABA_TEST_FORMAT="$work/formatted.jaba"
cp "$work/lesson/زده کړه.jaba" "$JABA_TEST_FORMAT"
"$JABA_TEST_CLI" singar_ka "$JABA_TEST_FORMAT"
"$JABA_TEST_CLI" wagora "$work/lesson/زده کړه.jaba" --diagnostics=machine 2>"$work/machine" && exit 1
export JABA_TEST_DIAGNOSTIC=$(cat "$work/machine")
"${CODE_BIN:-code}" --disable-gpu --disable-updates --disable-telemetry --disable-extensions --disable-workspace-trust \
  --user-data-dir="$work/profile" --extensions-dir="$work/extensions" \
  --extensionDevelopmentPath="$work/pkg/extension" \
  --extensionTestsPath="$PWD/tests/editor.js" "$work/lesson" "${@:2}"
