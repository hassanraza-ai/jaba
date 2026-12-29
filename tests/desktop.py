"""Native desktop acceptance. Run on the host under test with PYTHONUTF8=1."""
import os
from pathlib import Path
import platform
import shutil
import sys
import tempfile

import interop
from interop import case, cli, examples, run

win = sys.platform == "win32"
mac = sys.platform == "darwin"
suffix = ".exe" if win else ""
lib = "adapter" + (".dll" if win else ".dylib" if mac else ".so")
cc = ["clang-18" if sys.platform == "linux" else "clang", "-std=c17"]
rs = ["rustc","--edition=2024"]
print(platform.platform(), platform.machine(), flush=True)

with tempfile.TemporaryDirectory(prefix="Jaba ") as temp:
    interop.root = root = Path(temp).resolve()/"زده کړه"
    root.mkdir()
    shutil.copytree(examples.parent/"stats", root/"stats")
    interop.root = root/"stats"
    assert run(cli, "wachalawa") == "اوسط ۱۳.۰\n۲۰۲۴-۰۲-۲۹\n"
    interop.root = root
    for flags in ([], ["--release"]):
        for name, expected in [("tasks","54\n"), ("channels","27\n"), ("locks","0\n1\n42\n")]:
            run(cli, "jor", "kra", examples.parent/(name+".jaba"), *flags, "-o", "کار")
            for n in ("1","4"):
                assert run(root/("کار"+suffix), JABA_WORKERS=n) == expected
        print("Native project, tasks, channels and guards passed", flags, flush=True)

    bundle = root/"classroom"
    run(cli, "jor", "kra", "--library", "--release", examples/"api.jaba", "-o", bundle)
    run(sys.executable, "-B", "-c", r'''
import classroom as c
assert c.mean([12,15,12])==13 and c.echo("پښتو\0")=="پښتو\0"
try: c.mean([])
except ValueError: pass
else: raise AssertionError("missing checked failure")
''')
    loader = "PATH" if win else "DYLD_LIBRARY_PATH" if mac else "LD_LIBRARY_PATH"
    environment = {loader: str(bundle)+os.pathsep+os.environ.get(loader,"")}
    link = [bundle/"jaba.lib"] if win else ["-L", bundle, "-ljaba"]
    run(*cc,"-I",bundle,examples/"caller.c",*link,"-o","ccall"+suffix)
    run(root/("ccall"+suffix), **environment)
    run(*rs,examples/"caller.rs","-L",f"native={bundle}","-o","rcall"+suffix,JABA_LIB=str(bundle))
    run(root/("rcall"+suffix), **environment)
    print("C, Rust and Python callers passed", flush=True)

    (root/"src").mkdir()
    (root/"src/main.jaba").write_text(case("اوسط([12,15,12])")+case('تکرار("پښتو")')+case("اوسط([])"))
    manifest = root/"jaba.toml"
    manifest.write_text(interop.manifest.replace("adapter.so",lib))
    run(cli,"jor","kra","-o","app")
    app = root/("app"+suffix)
    assert lib in run(app)
    exports = ["-Wl,/EXPORT:class_mean,/EXPORT:repeat_text,/EXPORT:jaba_v1_release"] if win else ["-fPIC"]
    for command in [
        [*cc,"-I",bundle, "-dynamiclib" if mac else "-shared",*exports,examples/"adapter.c"],
        [*rs,"--crate-type=cdylib",examples/"adapter.rs"]
    ]:
        run(*command,"-o",lib)
        results = run(app).splitlines()
        assert results[:2]==["13.0","پښتو"] and "غلطي 10" in results[2],results
        (root/lib).unlink()
    shutil.copy(examples/"adapter.py",root)
    manifest.write_text(interop.manifest.replace('library = "adapter.so"',
        'library = "adapter.py"\npython = "' + Path(sys.executable).as_posix() + '"'))
    out = run(cli,"wachalawa").splitlines()
    assert out[:2]==["13.0","پښتو"] and "ValueError" in out[2],out
    print("C, Rust and Python providers and checked failures passed", flush=True)
