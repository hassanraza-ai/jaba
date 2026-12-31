#!/usr/bin/env bash
# Run only in a disposable Linux test environment with Xvfb, D-Bus and Vulkan.
# The isolated Zed profile trusts its generated lesson and records LSP output.
set -eu
cd "$(dirname "$0")/.."
: "${ZED_BIN:?Set ZED_BIN to the Zed libexec/zed-editor}"
test -x "$ZED_BIN"
cli=$(realpath "${1:-target/debug/jaba}")
test -x "$cli"
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
export HOME="$d" XDG_CONFIG_HOME="$d/config" XDG_DATA_HOME="$d/data" XDG_CACHE_HOME="$d/cache" XDG_RUNTIME_DIR="$d/run"
export PATH="$d/bin:$PATH" LIBGL_ALWAYS_SOFTWARE=1
pkg="$XDG_DATA_HOME/zed/extensions/installed/jaba"
mkdir -p "$pkg" "$d/bin" "$d/run" "$d/config/zed" "$d/lesson"
chmod 700 "$d/run"
cp -r editors/zed/{extension.toml,languages} "$pkg/"
cp editors/zed/target/wasm32-wasip2/release/jaba_zed.wasm "$pkg/extension.wasm"
printf '%s' '{"telemetry":{"diagnostics":false,"metrics":false},"auto_update":false,"session":{"trust_all_worktrees":true}}' >"$d/config/zed/settings.json"
printf '#!/bin/bash\n%q "$@" | tee %q\n' "$cli" "$d/server.log" >"$d/bin/jaba"
chmod +x "$d/bin/jaba"
printf 'نوم = "حسن"\nx = ["👋"،نام]\n' >"$d/lesson/زده کړه.jaba"
cd "$d"
dbus-run-session -- xvfb-run -a -s '-screen 0 1280x900x24' bash -ec '
  "$ZED_BIN" "$HOME/lesson/زده کړه.jaba" >"$HOME/output" 2>&1 &
  pid=$!
  trap "kill $pid 2>/dev/null || true" EXIT
  for n in {1..150}; do
    if grep -q J1001 server.log 2>/dev/null; then exit 0; fi
    if ! kill -0 "$pid" 2>/dev/null; then break; fi
    sleep 0.2
  done
  grep -Ei "jaba|vulkan|failed to load" data/zed/logs/Zed.log || tail output
  exit 1
'
python3 - <<'PY'
import json
from pathlib import Path

with Path("server.log").open("rb") as stream:
    while header := stream.readline():
        size = int(header.split(b":")[1])
        assert stream.readline() == b"\r\n"
        frame = json.loads(stream.read(size))
        if frame.get("method") == "textDocument/publishDiagnostics":
            for item in frame["params"]["diagnostics"]:
                if item["code"] == "J1001":
                    assert item["range"]["start"] == {"line": 1, "character": 10}
                    assert item["range"]["end"] == {"line": 1, "character": 13}
                    print("Zed launched Jaba and received the expected J1001 range")
                    raise SystemExit(0)
raise AssertionError("Missing J1001")
PY
