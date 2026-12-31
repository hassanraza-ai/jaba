#!/usr/bin/env bash
# Ubuntu CI only. Keep loopback for host IPC. Drop privileges before running
# any editor, fixture, VSIX or project inside the isolated network namespace.
set -eu
test "$(id -u)" != 0
sudo unshare --net -- /bin/bash -ec '
  ip link set lo up
  exec runuser -u "$1" -- env HOME="$2" CODE_BIN="$3" PATH="$4" \
    bash -ec "test -z \"\$(ip route)\"; xvfb-run -a env JABA_TEST_XVFB=1 scripts/editor-test.sh dist/jaba.vsix --no-sandbox; xvfb-run -a bash scripts/editor-restricted.sh dist/jaba.vsix; xvfb-run -a bash scripts/editor-lifecycle.sh dist/jaba.vsix dist/previous.vsix"
' bash "$(id -un)" "$HOME" "$CODE_BIN" "$PATH"
