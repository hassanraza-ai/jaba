"""Real C and Rust callers and providers. Libraries are never loaded at check time."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

cli = Path(sys.argv[1]).resolve()
examples = Path(__file__).resolve().parents[1] / "examples/bridge"
memory = ["valgrind", "--quiet", "--error-exitcode=99", "--leak-check=full",
          "--errors-for-leak-kinds=definite,indirect"]
manifest = '''[package]
name = "classroom"
version = "1.0.0"
compiler = "0.6.0"
entry = "src/main.jaba"

[foreign."اوسط"]
library = "adapter.so"
symbol = "class_mean"
params = ["ints"]
result = "decimal"

[foreign."تکرار"]
library = "adapter.so"
symbol = "repeat_text"
params = ["text"]
result = "text"
'''


def case(expr):
    return f'''وګوره {expr}
    کامياب(v)
        وليکه(v)
    غلطي(e)
        وليکه(e)
'''


def run(*args, fail=None, **env):
    p = subprocess.run(args, cwd=root, capture_output=True, text=True, timeout=50,
                       env={**os.environ, **env})
    assert (p.returncode == 0 if fail is None else p.returncode and fail in p.stderr), (
        args, p.returncode, p.stdout, p.stderr)
    return p.stdout


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        source = root / "src/main.jaba"
        source.parent.mkdir()
        project = root / "jaba.toml"
        project.write_text(manifest)
        source.write_text(case('اوسط("a")'))
        run(cli, "wagora", fail="اوسط (class_mean)")
        source.write_text(case("اوسط([12،15،12])") + case('تکرار("پښتو")') +
                          case("اوسط([])") + case("اوسط([9223372036854775807])"))
        project.write_text(manifest.replace('["ints"]', '["unknown"]'))
        run(cli, "wagora", fail="J6300")
        project.write_text(manifest)
        aggregate = root / "records.jaba"
        aggregate.write_text("جوړ_کړه Row\n    n: پوره شمېره\nښکاره کار_وکړه rows(xs: لړۍ[Row]) -> پوره شمېره\n    اوږدوالے(xs)\n")
        run(cli, "jor", "kra", "--library", aggregate, "-o", root / "records", fail="J6304")
        for mode, flags in enumerate([[], ["--release"]]):
            bundle = root / f"lib{mode}"
            build = [cli, "jor", "kra", "--library", examples / "api.jaba", "-o", bundle, *flags]
            run(*build)
            run(*build, fail="J6303")
            api = json.loads((bundle / "jaba.json").read_text())
            assert api["abi"] == 1
            assert [(f["name"], f["symbol"], f["params"], f["result"], f["wrapper"])
                    for f in api["functions"]] == [
                        ("score", "jaba_v1_f0", [1], 1, 0),
                        ("echo", "jaba_v1_f1", [4], 4, 0),
                        ("mean", "jaba_v1_f2", [5], 8, 1)]
            cc = ["clang-18", "-std=c17", "-I", bundle, "-Wall", "-Werror"]
            rs = ["rustc", "--edition=2024"]
            run(*cc, examples / "caller.c", "-L", bundle, "-ljaba", f"-Wl,-rpath,{bundle}", "-o", "ccall")
            run(*memory, "./ccall")
            run(*rs, examples / "caller.rs", "-L", f"native={bundle}", "-o", "rcall", JABA_LIB=str(bundle))
            run(*memory, "./rcall", LD_LIBRARY_PATH=str(bundle))
            run(cli, "wagora")
            run(cli, "jor", "kra", *flags, "-o", "app")
            missing = run("./app")
            assert "اوسط (class_mean)" in missing and "adapter.so" in missing, missing
            for compiler, extension in [(cc + ["-shared", "-fPIC"], "c"), (rs + ["--crate-type=cdylib"], "rs")]:
                adapter = root / "adapter.so"
                run(*compiler, examples / f"adapter.{extension}", "-o", adapter)
                out = run(*memory, "./app").splitlines()
                assert out[:2] == ["13.0", "پښتو"], out
                assert len(out) == 4 and all("غلطي 10" in s and "اوسط (class_mean)" in s
                                             and "main.jaba:" in s for s in out[2:]), out
                adapter.unlink()
            faults = Path(__file__).resolve().with_name("foreign-faults.c")
            run(*cc, "-shared", "-fPIC", faults, "-o", adapter)
            out = run(*memory, "./app").splitlines()
            assert len(out) == 4 and "د نتيجې قسم ناسم دے" in out[0], out
            assert "ناسم قيمت 3" in out[1] and all("غلطي 10" in x for x in out[2:]), out
            assert (root / "released").read_text() == "xxxx"
            (root / "released").unlink()
            adapter.unlink()
            print("C and Rust in both directions passed", flags, flush=True)
    print("10 foreign memory checks passed, including 8 rejected provider results")
