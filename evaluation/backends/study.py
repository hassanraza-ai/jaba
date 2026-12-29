"""Run locally with trusted fixtures. No public compiler option is installed."""

from pathlib import Path
from statistics import median
from time import perf_counter_ns
import ctypes as c
import random
import subprocess as sp
import sys
import tempfile

base = Path(__file__).resolve().parent
compiler = base / "target/release/jaba-backend-study"
cli = Path(sys.argv[1]).resolve()
source = base / "kernel.jaba"
clang = "clang-18"


def run(*args):
    return sp.check_output(args, text=True, cwd=root, timeout=120)


def measure(build, n=5):
    times = []
    for i in range(n):
        start = perf_counter_ns()
        build()
        times.append((perf_counter_ns() - start) / 1e6)
    return round(median(times), 3)


def reference(x, y):
    for n in [x * 7, y - 3, x * 7 + y - 3]:
        if not -(1 << 63) <= n < 1 << 63:
            return 5001, None
    return 0, n


rng = random.Random(318)
edge = [-(1 << 63), -(1 << 62), -3, 0, 3, 5, (1 << 62), (1 << 63) - 1]
samples = [(x, y) for x in edge for y in edge]
for bits in (12, 60, 63):
    samples.extend(
        (rng.randrange(-(2**bits), 2**bits), rng.randrange(-(2**bits), 2**bits))
        for _ in range(500)
    )


def check(lib):
    kernel = c.CDLL(str(lib)).kernel
    kernel.argtypes = [c.c_int64, c.c_int64, c.POINTER(c.c_int64)]
    kernel.restype = c.c_int
    for x, y in samples:
        out = c.c_int64(37)
        code = kernel(x, y, c.byref(out))
        expect, value = reference(x, y)
        assert (code, out.value) == (expect, value if expect == 0 else 37), (
            x,
            y,
            code,
            out.value,
            expect,
        )


def bench(options, tag):
    run(clang, "-O2", base / "driver.c", *options, "-o", "bench")
    shared = root / f"{tag}.so"
    run(clang, "-fPIC", "-shared", "-O2", base / "driver.c", *options, "-o", shared)
    check(shared)
    return median(map(float, run("./bench").split()))


with tempfile.TemporaryDirectory() as temp:
    root = Path(temp)
    print(
        run(clang, "--version").splitlines()[0],
        len(samples),
        "checked vectors per path",
    )
    for mode, ext in [("c", "c"), ("llvm", "ll"), ("clif", "o")]:
        intermediate = root / f"program.{ext}"
        obj = root / "program.o"

        def generate():
            run(compiler, mode, source, intermediate)
            if mode != "clif":
                run(clang, "-O2", "-Wno-override-module", "-c", intermediate, "-o", obj)

        duration = measure(generate)
        print(
            mode,
            duration,
            "ms to object",
            obj.stat().st_size,
            "object bytes",
            bench([obj], mode),
            "ns/call",
            flush=True,
        )

    def production():
        import shutil

        bundle = root / "bundle"
        if bundle.exists():
            shutil.rmtree(bundle)
        run(cli, "jor", "kra", source, "--release", "--library", "-o", bundle)

    cost = measure(production, 3)
    lib = root / "bundle/libjaba.so"
    print(
        "production",
        cost,
        "ms to library",
        lib.stat().st_size,
        "library bytes",
        bench(["-DJABA_PRODUCTION", "-Ibundle", lib], "production"),
        "ns/ABI call",
    )
    for mode in ["llvm", "clif", "c"]:
        bad = root / "bad.jaba"
        bad.write_text(source.read_text().replace("x * 7", "x / 7"))
        p = sp.run([compiler, mode, bad, "bad.o"], cwd=root, capture_output=True)
        assert (
            p.returncode
            and b"unsupported IR" in p.stderr
            and not (root / "bad.o").exists()
        )
    print("Unsupported division rejected by all three experiments")
