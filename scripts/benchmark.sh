#!/bin/sh
# Local observations only. Times include process startup.
set -eu
cd "$(dirname "$0")/.."
cli=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
grep -m1 'model name' /proc/cpuinfo
for n in 1000 10000 20000; do
    python3 -c 'import sys
for i in range(int(sys.argv[1])):
    print("ټاکلے v%d = %d"%(i,i))' "$n" > "$work/size.jaba"
    wc -c "$work/size.jaba"
    /usr/bin/time -f "check $n constants | %e s | %M KiB" "$cli" wagora "$work/size.jaba"
done
/usr/bin/time -f 'build | %e s | %M KiB' "$cli" jor kra examples/score.jaba --release -o "$work/score"
wc -c "$work/score"
/usr/bin/time -f 'run 100 times | %e s | %M KiB' sh -ec '
   i=0
   while [ "$i" -lt 100 ]; do
       "$1" >/dev/null
       i=$((i+1))
   done' sh "$work/score"
python3 scripts/compare.py "$cli"
