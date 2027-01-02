"""P1 exit checks. On Linux, also observe live handles on generated fault exits."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from interop import memory

aliased = '''کار_وکړه first(s = " ۴۲ ") -> ليک
    t = صفا_کړه(s)
    parts = جلا_کړه(t، t)
    وليکه(اوږدوالے(parts))
    که اوږدوالے(t) > ۰ نو
        واپس ورکړه نقل(کرښې(t)[۰])
    "empty"
s = first()
وګوره شمېره_ولوله(s)
    کامياب(n)
        وليکه(n)
    غلطي(e)
        وليکه("غلطي")
وليکه(s)
'''
partial = '''کار_وکړه lookup(xs: لړۍ[ليک]، i: پوره شمېره) -> ليک
    نقل(xs[i])
xs = ["حسن"]
وليکه(xs[۰])
row = (نقل(xs)، lookup(xs، ۲))
وليکه(row[۱])
'''
# Acknowledgment guarantees the worker has received the owned text snapshot
# before the parent faults. Group teardown must cancel and join the child.
cancel = '''کار_وکړه child(ready: چينل, name: ليک) -> پوره شمېره
    وګوره ولېږه(ready, 42, 5000)
        کامياب(_ok)
            تر څو اوږدوالے(name) > 0
                x = نقل(name)
        غلطي(e)
            واپس ورکړه -1
    0
ready = چينل(1)
job = بې_انتظاره(child(ready, "حسن"))
وګوره واخله(ready, 5000)
    کامياب(n)
        وليکه(n)
    غلطي(e)
        وليکه(e)
وليکه(۱ / ۰)
'''
append = '''بدلېدونکی xs = ["حسن"]
ورزيات_کړه(xs، نقل(xs[۰]))
وليکه(xs[۱])
ورزيات_کړه(xs، "مريم")
وليکه(xs[۲])
وليکه(xs[۳])
'''
cases = [
    (append, "حسن\nمريم\n", ":6:", "J5004"),
    (aliased, "2\n42\n۴۲\n", None, None),
    (aliased.replace("۴۲", "پښتو"), "2\nغلطي\nپښتو\n", None, None),
    (partial, "حسن\n", ":2:", "J5004"),
    (cancel, "42\n", ":16:", "J5002"),
]


def observe(work):
    shim = work / "live.c"
    shim.write_text("""#include <stdio.h>
extern size_t __real_jb_live(void);
size_t __wrap_jb_live(void) {
    size_t live = __real_jb_live();
    fprintf(stderr, "P1 live=%zu\\n", live);
    return live;
}
""")
    wrapper = work / "clang-18"
    wrapper.write_text("""#!/bin/sh
exec "$TEST_CLANG" "$TEST_SHIM" "$@" -Wl,--wrap=jb_live
""")
    wrapper.chmod(0o700)
    env = dict(os.environ, TEST_CLANG=shutil.which("clang-18"), TEST_SHIM=str(shim), JABA_CC=str(wrapper),
               PATH=str(work) + os.pathsep + os.environ["PATH"], JABA_WORKERS="1")
    return env


cli = Path(sys.argv[1]).resolve(strict=True)
with tempfile.TemporaryDirectory(prefix="jaba-cleanup-") as tmp:
    work = Path(tmp)
    src = work / "check.jaba"
    app = work / ("app.exe" if os.name == "nt" else "app")
    instrument = sys.platform == "linux" and "--portable" not in sys.argv[2:]
    env = observe(work) if instrument else dict(os.environ, JABA_WORKERS="1")
    env.pop("JABA_NO_SLOT_OPT", None)
    for program, expected, location, fault in cases:
        src.write_bytes(program.encode("utf-8"))
        results = []
        for flags in ([], ["--release"]):
            for mode in (dict(env, JABA_NO_SLOT_OPT="1"), env):
                subprocess.run([cli, "jor", "kra", src, "-o", app, *flags],
                               env=mode, cwd=work, timeout=30, check=True)
                command = [*memory, "--fair-sched=yes", app] if instrument and program == cancel else [app]
                p = subprocess.run(command, cwd=work, env=mode, timeout=45, capture_output=True,
                                   text=True, encoding="utf-8")
                assert p.returncode == (3 if location else 0) and p.stdout == expected, p
                diagnostic = p.stderr
                if instrument:
                    marker, _, diagnostic = diagnostic.partition("\n")
                    assert marker == "P1 live=0" and "P1 live=" not in diagnostic, p
                if location:
                    assert location in diagnostic and fault in diagnostic, p
                else:
                    assert not diagnostic, p
                results.append((p.returncode, p.stdout, diagnostic))
        assert len(set(results)) == 1, results
    print(f"{4 * len(cases)} cleanup checks passed across both build modes and both slot lowerings")
