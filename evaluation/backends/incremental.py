"""One-build-session prototype. Always recheck the whole Jaba source.
Only cache objects derived from byte-identical verified function bodies."""

from pathlib import Path
import subprocess as sp
import sys
from statistics import median
from time import perf_counter_ns
import tempfile

base = Path(__file__).resolve().parent
compiler = base / "target/release/jaba-backend-study"
cli = Path(sys.argv[1]).resolve()
flags = ("clang-18", "-std=c17", "-O2")
driver = """#include <stdint.h>
#include <stdio.h>
extern int k0(int64_t,int64_t,int64_t*);
extern int k1(int64_t,int64_t,int64_t*);
int main(void){
    int64_t v,w;
    if(k0(5,8,&v) || k1(v,4,&w))return 3;
    printf("%lld\\n",(long long)w);
}
"""


def run(*cmd):
    return sp.check_output(cmd, cwd=root, stderr=sp.PIPE, text=True, timeout=30)


def build(scale, second, cache, label):
    # The shared constant is a dependency of the first function only.
    source = (base / "kernel.jaba").read_text().replace("x * 7", "x * scale")
    other = (base / "portable.jaba").read_text().replace("x + y", second)
    shared = f"ټاکلے scale = {scale}\n"
    src = shared + source + "\n" + other + "\nوليکه(جمع(حساب(5,8),4))\n"
    program = root / "all.jaba"
    program.write_text(src)
    exe = root / label
    exe.unlink(missing_ok=True)
    start = perf_counter_ns()
    run(cli, "wagora", program)
    objects = []
    built = 0
    for i, part in enumerate([source, other]):
        unit = root / f"part{i}.jaba"
        unit.write_text(shared + part)
        run(compiler, "c", unit, "part.c")
        text = (root / "part.c").read_text().replace("int kernel(", f"int k{i}(")
        key = (flags, text)
        if key not in cache:
            obj = root / f"{label}-{len(cache)}.o"
            (root / "part.c").write_text(text)
            run(*flags, "-c", "part.c", "-o", obj)
            cache[key] = obj
            built += 1
        objects.append(cache[key])
    run(*flags, *objects, "driver.o", "-o", exe)
    elapsed = (perf_counter_ns() - start) / 1e6
    return built, run(exe), elapsed


with tempfile.TemporaryDirectory() as d:
    root = Path(d)
    (root / "driver.c").write_text(driver)
    run(*flags, "-c", "driver.c", "-o", "driver.o")
    measurements = {}
    for trial in range(5):
        cache = {}
        for name, scale, second, rebuilds in [
            ("initial", 7, "x + y", 2),
            ("unchanged", 7, "x + y", 0),
            ("body", 7, "x - y", 1),
            ("constant", 8, "x - y", 1),
            ("revert", 7, "x + y", 0),
        ]:
            built, out, inc = build(scale, second, cache, "partial")
            _, full, cold = build(scale, second, {}, "clean")
            assert built == rebuilds and out == full, (name, built, out, full)
            if not trial:
                assert out == run(cli, "wachalawa", "all.jaba", "--release")
            measurements.setdefault(name, []).append((inc, cold))
        size = len(cache)
        try:
            build(7, "x + missing", cache, "partial")
        except sp.CalledProcessError as err:
            assert (
                "J1001" in err.stderr
                and not (root / "partial").exists()
                and len(cache) == size
            )
        else:
            raise AssertionError("invalid edit was built")
    for name, times in measurements.items():
        print(
            name, "ms incremental / clean", *(round(median(t), 3) for t in zip(*times))
        )
    print("All outputs matched. Invalid edits rejected without a stale executable.")
