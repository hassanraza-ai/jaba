"""Compare identical checked inputs using trusted local Lite and Complete kits."""
from pathlib import Path
from statistics import median
import subprocess as sp
import sys
import tempfile
import time

from vectors import check, samples

base = Path(__file__).resolve().parent
study = base / "target/release/jaba-backend-study"
examples = base.parents[1] / "examples"
lite, complete = [Path(arg).resolve() for arg in sys.argv[1:]]
clang = ["clang-18"]
zig = [complete/"toolchain/zig", "cc", "-target", "x86_64-linux-gnu.2.39"]
for name in ("bin/jaba", "lib/libjaba_runtime.a"):
    assert (lite/name).read_bytes() == (complete/name).read_bytes()


def run(*cmd):
    return sp.run(cmd, timeout=90, cwd=root, check=True, stdout=sp.PIPE)


def measure(label, commands, product):
    # Warm filesystem and tool caches before comparing three complete builds.
    times, peaks = [], []
    for i in range(4):
        if product.exists():
            product.unlink()
        start = time.perf_counter()
        peak = 0
        for command in commands:
            run("/usr/bin/time", "-o", "rss", "-f", "%M", *command)
            peak = max(peak, int((root/"rss").read_text()))
        if i:
            times.append(round((time.perf_counter()-start)*1000, 2))
            peaks.append(peak)
    print(label, median(times), "ms", max(peaks), "KiB", product.stat().st_size, "bytes", flush=True)


with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    source = base/"kernel.jaba"
    for label, mode, ext, backend in [
        ("C17 Lite", "c", "c", clang), ("C17 Complete", "c", "c", zig),
        ("LLVM", "llvm", "ll", clang), ("Cranelift", "clif", "o", None),
    ]:
        intermediate = root/("program."+ext)
        obj = root/"program.o"
        commands = [[study, mode, source, intermediate]]
        if backend:
            commands.append([*backend, "-O2", "-Wno-override-module", "-c", intermediate, "-o", obj])
        measure(label, commands, obj)
        library = root/(mode+ext+str(len(backend or []))+".so")
        run(*clang, "-shared", obj, "-o", library)
        check(library)
    print(len(samples), "checked ABI vectors per object path")
    for name, program, outcome in [
        ("array", 'xs = ["حسن", "مريم"]\nوليکه(xs[۱])\n', "مريم\n"),
        ("fault", 'وليکه(۱ / ۰)\n', "J5002"),
        ("task", (examples/"tasks.jaba").read_text(), "54\n"),
        ("ABI", (examples/"bridge/api.jaba").read_text(), None),
    ]:
        src = root/(name+".jaba")
        src.write_text(program)
        for mode in ("c", "llvm", "clif"):
            rejected = sp.run([study, mode, src, root/"bad.o"], capture_output=True, timeout=15)
            assert rejected.returncode and b"unsupported IR" in rejected.stderr and not (root/"bad.o").exists(), rejected
        for label, kit in (("Lite", lite), ("Complete", complete)):
            cli = kit/"bin/jaba"
            # Distinct destinations keep output ownership checks in force.
            outputs, peaks, times = [], [], []
            for n in range(4):
                out = root/f"{name}-{label}-{n}"
                flags = ["--library"] if outcome is None else []
                start = time.perf_counter()
                run("/usr/bin/time", "-o", "rss", "-f", "%M", cli, "jor", "kra",
                    src, "--release", *flags, "-o", out)
                if n:
                    times.append(round((time.perf_counter()-start)*1000, 2))
                    peaks.append(int((root/"rss").read_text()))
                if outcome is None:
                    symbols = run("nm", "-D", "--defined-only", out/"libjaba.so").stdout
                    assert {line.split()[-1] for line in symbols.splitlines()} == {
                        b"jaba_v1_f0", b"jaba_v1_f1", b"jaba_v1_f2", b"jaba_v1_release"}, symbols[:250]
                    run(*clang, "-I", out, examples/"bridge/caller.c", "-L", out,
                        "-ljaba", f"-Wl,-rpath,{out}", "-o", "caller")
                    run("./caller")
                    outputs.append((out/"libjaba.so").stat().st_size)
                else:
                    result = sp.run([out], capture_output=True, text=True, timeout=10)
                    if name == "fault":
                        assert result.returncode == 3 and outcome in result.stderr and ":1:" in result.stderr
                    else:
                        assert result.returncode == 0 and result.stdout == outcome and not result.stderr, result
                    outputs.append(out.stat().st_size)
            print(label, name, median(times), "ms", max(peaks), "KiB", median(outputs), "bytes", flush=True)
