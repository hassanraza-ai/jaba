#!/usr/bin/env bash
# Run on the isolated CI display with a fresh profile and no network.
set -eu
work=$(mktemp -d)
trap 'sleep 1; rm -rf "$work"' EXIT
probe="$work/extensions/local.trust-probe-1.0.0"
mkdir -p "$probe" "$work/profile/User" "$work/lesson" "$work/bin"
unzip -q "$1" -d "$work/unpacked"
version=$(node -p "require('./editors/vscode/package.json').version")
mv "$work/unpacked/extension" "$work/extensions/hassanraza-ai.jaba-pashto-$version"
cp tests/restricted.js "$probe/main.js"
cat >"$probe/package.json" <<'JSON'
{"name":"trust-probe","publisher":"local","version":"1.0.0","engines":{"vscode":"^1.90.0"},"main":"main.js","activationEvents":["onStartupFinished"],"capabilities":{"untrustedWorkspaces":{"supported":true}}}
JSON
# Dismiss the startup question without granting trust to the generated folder.
cat >"$work/profile/User/settings.json" <<'JSON'
{"security.workspace.trust.enabled":true,"security.workspace.trust.startupPrompt":"never","workbench.startupEditor":"none"}
JSON
printf 'نوم' >"$work/lesson/زده کړه.jaba"
printf '#!/bin/bash\ntouch %q\nexit 1\n' "$work/started" >"$work/bin/jaba"
chmod +x "$work/bin/jaba"
export PATH="$work/bin:$PATH" JABA_TRUST_REPORT="$work/result"
timeout 45 "$CODE_BIN" --disable-gpu --disable-updates --disable-telemetry --no-sandbox \
  --user-data-dir="$work/profile" --extensions-dir="$work/extensions" "$work/lesson" || {
  grep -Ei 'probe|jaba|trust' "$work"/profile/logs/*/window*/exthost/exthost.log || true
  exit 1
}
cat "$work/result"
grep -qx 'Restricted editing passed' "$work/result"
test ! -e "$work/started"
