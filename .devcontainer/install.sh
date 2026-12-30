#!/bin/sh
set -eu
test "$(uname -m)" = x86_64
dest=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
name=jaba-0.6.0-linux-x86_64.tar.gz
if [ "$#" = 2 ]; then
    cp "$2" "$work/$name"
else
    curl -fsSL --retry 3 "https://hassanraza-ai.github.io/jaba/downloads/$name" -o "$work/$name"
fi
mkdir -p "$dest"
(cd "$work" && echo "42c1eec9a93121457f4acc26d74852e532e88f211add136bfdd906fa91805b69  $name" | sha256sum -c -)
tar -xzf "$work/$name" --strip-components=1 -C "$dest"
"$dest/bin/jaba" --version
test "$("$dest/bin/jaba" wachalawa "$dest/examples/score.jaba")" = "حسن — 18"
