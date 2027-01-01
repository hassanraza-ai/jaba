#!/bin/sh
set -eu
root=$PWD
bin=${JABA_TEST_BIN:-"$root/target/debug"}
test -x "$bin/jaba"
export PATH="$bin:$PATH"
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
export HOME="$work" XDG_CONFIG_HOME="$work/config" XDG_DATA_HOME="$work/data" XDG_STATE_HOME="$work/state" XDG_CACHE_HOME="$work/cache"
jaba editor helix --connect
jaba editor neovim --connect
printf 'نوم="حسن"\nوليکه(نام)\n' > "$work/زده کړه.jaba"
hx --health jaba | tee "$work/health"
grep -Fq "$bin/jaba" "$work/health"
python3 tests/helix.py
nvim --headless "$work/زده کړه.jaba" -c "luafile $root/tests/neovim.lua"
jaba editor helix --disconnect
jaba editor neovim --disconnect
