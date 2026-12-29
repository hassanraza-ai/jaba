"""Exercise the Python worker and importable library without pip."""
from pathlib import Path
import sys
import tempfile

import interop
from interop import case, cli, examples, run

with tempfile.TemporaryDirectory() as temp:
    interop.root = root = Path(temp)
    project = root / "jaba.toml"
    source = root / "src/main.jaba"
    source.parent.mkdir()
    module = root / "adapter.py"
    manifest = interop.manifest.replace('library = "adapter.so"',
                'library = "adapter.py"\npython = "python3"\ntimeout_ms = 3000')
    project.write_text(manifest)
    source.write_text(case("اوسط([12,15,12])") + case("اوسط([])") + case('تکرار("پښتو")'))
    run(cli, "wagora")
    run(cli, "jor", "kra", "-o", "app")
    assert "FileNotFoundError" in run("./app")
    module.write_text("import jaba_missing_test_module")
    assert "ModuleNotFoundError" in run("./app")
    module.write_text("import os; os._exit(42)")
    assert "42" in run("./app")
    module.write_text("def class_mean(x): return 0.5")
    out = run("./app")
    assert "TypeError" in out and "AttributeError" in out, out
    module.write_text((examples / "adapter.py").read_text() + '\nprint("debug")\n')
    for flags in ([], ["--release"]):
        run(cli, "jor", "kra", *flags, "-o", "app")
        results = run("./app").splitlines()
        assert len(results) == 3 and results[::2] == ["13.0", "پښتو"], results
        assert "اوسط (class_mean)" in results[1] and "ValueError — empty" in results[1], results
    source.write_text(case("اوسط([1])"))
    project.write_text(manifest.replace("python3", "no-such-jaba-python"))
    assert "no-such-jaba-python" in run(cli, "wachalawa")
    project.write_text(manifest.replace("3000", "0"))
    run(cli, "wagora", fail="J6300")
    project.write_text(manifest.replace("3000", "100"))
    module.write_text("import time; time.sleep(10)")
    assert "timeout 100 ms" in run(cli, "wachalawa")
    # A virtual environment can be chosen by a relative path containing spaces.
    (root / "my interpreter").symlink_to(sys.executable)
    source.write_text(case("اوسط([1,2])"))
    project.write_text(manifest.replace("python3", "./my interpreter"))
    module.write_text("from decimal import Decimal\ndef class_mean(xs):return Decimal('-0.000002')")
    assert run(cli, "wachalawa") == "-0.000002\n"
    # Check version guard against a simulated older runtime.
    values = (examples.parents[1] / "crates/runtime/src/values.py").read_text()
    run(sys.executable, "-I", "-c", values+"\nsys.version_info=(3,9)\n_version()", fail="3.10+")
    api = root / "api.jaba"
    api.write_text((examples / "api.jaba").read_text() + '''
ښکاره کار_وکړه نمرې(xs: لړۍ[پوره شمېره]) -> لړۍ[پوره شمېره]
    نقل(xs)

ښکاره کار_وکړه money(x: اعشاري شمېره) -> اعشاري شمېره
    x

ښکاره کار_وکړه best(xs: لړۍ[پوره شمېره]) -> امکان[پوره شمېره]
    لوے(xs)
''')
    run(cli, "jor", "kra", "--release", "--library", api, "-o", "classroom")
    run(sys.executable, "-B", "-c", '''
import classroom as c
from decimal import Decimal, localcontext

def raises(error, f, *args):
    try:
        f(*args)
    except error:
        return
    raise AssertionError((f, args))
for i in range(200):
    assert c.score(i) == i + 2
    assert c.mean([12, 15, 12]) == Decimal("13")
    assert c.echo("پښتو\\0") == "پښتو\\0"
    assert c.echo("") == ""
    assert c.نمرې([12,15,-12]) == [12,15,-12]
    assert c.نمرې(b"abc") == [97,98,99]
    assert c.best([]) is None and c.best([0]) == 0
    raises(ValueError, c.mean, [])
with localcontext() as ctx:
    ctx.prec = 2
    assert c.money(Decimal("-12345.012345")) == Decimal("-12345.012345")
raises(ValueError, c.money, Decimal("0.0000001"))
raises(OverflowError, c.score, 2**63)
raises(RuntimeError, c.score, 2**63-1)
raises(TypeError, c.score, True)
raises(TypeError, c.score)
raises(TypeError, c.echo, b"bytes")
''')
    print("Python worker failures, exact values and 200 import rounds passed")
