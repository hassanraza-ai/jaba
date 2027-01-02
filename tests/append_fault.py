"""Ubuntu Lite only. Force append failure after both owned arguments are live."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def exercise(cli, work):
    src = work / "append.jaba"
    src.write_text('بدلېدونکی xs = ["حسن"]\nورزيات_کړه(xs، نقل(xs[۰]))\nوليکه(xs[۱])\n')
    shim = work / "fail.c"
    shim.write_text("""#include <stdio.h>
#include <stdint.h>
typedef struct {int64_t tag,n;} V;
V __wrap_jb_append(V root, V item) {
    fprintf(stderr,"copy %lld %lld\\n",(long long)root.tag,(long long)item.tag);
    return (V){6,7};
}
V __wrap_jb_append_mut(V root, V item) {
    fprintf(stderr,"move %lld %lld\\n",(long long)root.tag,(long long)item.tag);
    return (V){6,7};
}
extern size_t __real_jb_live(void);
size_t __wrap_jb_live(void) {
    size_t live = __real_jb_live();
    fprintf(stderr,"live %zu\\n",live);
    return live;
}
""")
    wrapper = work / "wrap"
    wrapper.write_text("""#!/bin/sh
exec "$CLANG" "$SHIM" "$@" -Wl,--wrap=jb_append,--wrap=jb_append_mut,--wrap=jb_live
""")
    wrapper.chmod(0o700)
    env = dict(os.environ, JABA_CC=str(wrapper), CLANG=shutil.which("clang-18"), SHIM=str(shim))
    env.pop("JABA_NO_SLOT_OPT", None)
    env.pop("JABA_SLOT_METRICS", None)
    diagnostics = []
    for flags in ([], ["--release"]):
        for path, opts in [("copy", dict(env, JABA_NO_SLOT_OPT="1")), ("move", env)]:
            app = work / path
            subprocess.run([cli, "jor", "kra", src, "-o", app, *flags],
                           env=opts, cwd=work, timeout=30, check=True)
            p = subprocess.run([app], capture_output=True, text=True, cwd=work, env=opts, timeout=10)
            assert p.returncode == 3 and not p.stdout, p
            name, live, diagnostic = p.stderr.split("\n", 2)
            assert name == path + " 5 4" and live == "live 0", p
            assert ":2:" in diagnostic and "J5007" in diagnostic and "حافظه کمه ده" in diagnostic, p
            diagnostics.append(diagnostic)
    assert len(set(diagnostics)) == 1, diagnostics
    print("4 forced append faults retained the diagnostic and released all slots")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        exercise(Path(sys.argv[1]).resolve(strict=True), Path(tmp))
