"""Ubuntu 24.04 instrumented C and adapter checks. Supply a built compiler.

Use Clang 18 and Ubuntu's libasan8/libubsan1. The linked Rust archive is
unmodified. The production CLI and host compiler search path stay untouched.
"""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
import tempfile

cli = Path(sys.argv[1]).resolve(strict=True)
root = Path(__file__).resolve().parents[1]
compiler = shutil.which("clang-18")
assert compiler and sys.platform == "linux"
pairs = json.loads((root / "tests/ownership.json").read_text())
fault = '''کار_وکړه lookup(xs: لړۍ[ليک]، i: پوره شمېره) -> ليک
    نقل(xs[i])
xs = ["حسن"]
row = (نقل(xs)، lookup(xs، ۲))
وليکه(row[۱])
'''
cancel = '''کار_وکړه child(name: ليک) -> پوره شمېره
    تم_شه(10000)
    اوږدوالے(name)
job = بې_انتظاره(child("مريم"))
تم_شه(5)
وليکه(لغوه_کړه(job))
وګوره انتظار(job)
    کامياب(n)
        وليکه(n)
    غلطي(e)
        وليکه(e)
'''

with tempfile.TemporaryDirectory(prefix="jaba-san-") as tmp:
    work = Path(tmp)
    # Clang's instrumentation with the distribution's shared runtimes.
    # GCC's UBSan runtime lacks Clang's indirect function type check.
    wrapper = work / "clang-18"
    wrapper.write_text('''#!/bin/sh
set -eu
mode=-no-pie
for arg in "$@"; do
    if [ "$arg" = -shared ]; then mode=-fPIC; fi
done
exec "$JABA_TEST_CLANG" "$mode" -fsanitize=address,undefined -fno-sanitize=function \\
    -fno-sanitize-link-runtime -fno-omit-frame-pointer -lasan -lubsan "$@"
''')
    wrapper.chmod(0o700)
    env = {
        "PATH": os.pathsep.join([tmp, "/usr/bin", "/bin"]),
        "HOME": tmp,
        "JABA_TEST_CLANG": compiler,
        "JABA_CC": str(wrapper),
        "JABA_WORKERS": "1",
        "ASAN_OPTIONS": "detect_leaks=1:halt_on_error=1",
        "UBSAN_OPTIONS": "halt_on_error=1:print_stacktrace=1",
    }

    def run(*command, status=0):
        proc = subprocess.run(command, cwd=work, env=env, input="", capture_output=True,
                              text=True, timeout=40)
        assert proc.returncode == status, (command, proc.returncode, proc.stderr)
        assert "Sanitizer" not in proc.stderr and "runtime error:" not in proc.stderr, proc.stderr
        return proc

    def instrumented(path):
        symbols = run("nm", "-D", path).stdout
        assert "__asan_init" in symbols and "__ubsan_handle_" in symbols, path

    for mode, flags in enumerate([[], ["--release"]]):
        folder = work / str(mode)
        folder.mkdir()
        def build(name, src):
            source = folder / (name + ".jaba")
            source.write_text(src)
            exe = folder / name
            run(cli, "jor", "kra", source, *flags, "-o", exe)
            instrumented(exe)
            return exe

        for i, pair in enumerate(pairs):
            program = build("pair" + str(i), pair["valid"])
            assert run(program).stdout == pair["output"] + "\n", pair["name"]
        assert "J5004" in run(build("partial", fault), status=3).stderr
        assert run(build("cancel", cancel)).stdout == "سم\nکار لغوه شو\n"

        api = root / "examples/bridge"
        lib = folder / "bundle"
        run(cli, "jor", "kra", "--library", api / "api.jaba", *flags, "-o", lib)
        instrumented(lib / "libjaba.so")
        caller = folder / "caller"
        run(wrapper, "-std=c17", "-I", lib, api / "caller.c", "-L", lib,
            "-ljaba", f"-Wl,-rpath,{lib}", "-o", caller)
        instrumented(caller)
        run(caller)
        print(len(pairs), "pairs, partial initialization, cancellation and C adapter passed", flags, flush=True)
