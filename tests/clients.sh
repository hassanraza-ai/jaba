#!/bin/sh
set -eu
root=$PWD
export PATH="$root/target/debug:$PATH"
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
export XDG_CONFIG_HOME="$work/config" XDG_DATA_HOME="$work/data" XDG_STATE_HOME="$work/state" XDG_CACHE_HOME="$work/cache"
mkdir -p "$XDG_CONFIG_HOME/helix"
cp editors/helix/languages.toml "$XDG_CONFIG_HOME/helix/"
printf 'نوم="حسن"\nوليکه(نام)\n' > "$work/زده کړه.jaba"
hx --health jaba | tee "$work/health"
grep -q 'target/debug/jaba' "$work/health"
python3 tests/helix.py
nvim --headless -u "$root/editors/neovim/jaba.lua" "$work/زده کړه.jaba" -c "luafile $root/tests/neovim.lua"
