"""Session invalidation and independent Linux builds, using disposable copies."""
from contextlib import contextmanager
import json
import os
from pathlib import Path
import select
import shutil
import subprocess as sp
import sys
import tempfile

cli = Path(sys.argv[1]).resolve(strict=True)
school = Path(__file__).resolve().parents[1] / "examples/school"
checks = 0


def run(project, *args, status=0):
    p = sp.run(args, cwd=project, capture_output=True, text=True, timeout=40)
    assert p.returncode == status, (args, p)
    return p


@contextmanager
def session(project, binary, env):
    child = sp.Popen([binary, "jor", "kra", "--session"], cwd=project, env=env,
                     stdin=sp.PIPE, stdout=sp.PIPE, text=True)

    def send(command, checked=None, linked=None, ok=True):
        global checks
        child.stdin.write(command + "\n")
        child.stdin.flush()
        assert select.select([child.stdout], [], [], 45)[0], command
        result = json.loads(child.stdout.readline())
        assert result["ok"] == ok, (command, result)
        if ok:
            assert (result["reuse_check"], result["reuse_build"]) == (checked, linked), (command, result)
        checks += 1
        return result

    try:
        yield send
        child.stdin.write("بس\n")
        child.stdin.flush()
        assert child.wait(timeout=5) == 0
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()


with tempfile.TemporaryDirectory(prefix="ژبه ") as tmp:
    root = Path(tmp)
    first, second = [shutil.copytree(school, root / name) for name in ("اول", "بل")]
    binary = root / "jaba"
    shutil.copy2(cli, binary)
    archive = root / "libjaba_runtime.a"
    shutil.copy2(cli.with_name(archive.name), archive)
    # Change the target description and simulate a link failure independently.
    driver = root / "clang-18"
    driver.write_text("""#!/bin/sh
set -eu
if [ "$1" = "--version" ]; then
    cat "$TEST_DIR/target"
elif [ -f "$TEST_DIR/fail" ]; then
    exit 1
else
    exec /usr/bin/clang-18 "$@"
fi
""")
    driver.chmod(0o700)
    target = root / "target"
    target.write_text("test target A")
    env = dict(os.environ, TEST_DIR=tmp, PATH=tmp+os.pathsep+os.environ["PATH"])
    with session(first, binary, env) as a, session(second, binary, env) as b:
        exe = first / "school"
        src = first / "src"
        module = src / "حساب.jaba"
        old = module.read_text()
        entry = src / "main.jaba"
        a("وګوره", False)
        a("wagora", True)
        assert not exe.exists()
        a("جوړ کړه", True, False)
        before = exe.stat()
        a("jor kra", True, True)
        assert exe.stat().st_ino == before.st_ino
        b("jor kra", False, False)
        assert run(first, exe).stdout == run(second, cli, "wachalawa").stdout == "18\n20\n"
        a("jor kra --release", True, False)
        a("jor kra --release", True, True)
        changed = old.replace("    20", "    21")
        module.write_text(changed)
        a("jor kra --release", False, False)
        assert run(first, exe).stdout == run(first, cli, "wachalawa", "--release").stdout == "18\n21\n"
        b("jor kra", True, True)
        assert run(second, "./school").stdout == "18\n20\n"
        module.write_text(changed.replace("a + b", "a + missing"))
        bad = a("wagora", ok=False)
        cold = run(first, cli, "wagora", "--diagnostics=machine", status=1)
        assert bad["diagnostics"] == list(map(json.loads, cold.stderr.splitlines()))
        module.rename(src / "math.jaba")
        a("wagora", ok=False)
        (src / "math.jaba").write_text(changed.replace("برخه حساب", "برخه math"))
        entry.write_text(entry.read_text().replace("حساب", "math"))
        a("jor kra", False, False)
        assert run(first, exe).stdout == run(first, cli, "wachalawa").stdout
        target.write_text("test target B")
        a("jor kra", True, False)
        backup = root / "saved.a"
        archive.rename(backup)
        a("jor kra", ok=False)
        backup.rename(archive)
        a("jor kra", False, False)
        # A valid, empty archive member changes the digest but not the ABI.
        (root / "note").write_text("version B")
        run(root, "ar", "r", archive, "note")
        a("jor kra", True, False)
        a("jor kra", True, True)
        (root / "fail").touch()
        a("jor kra --release", ok=False)
        assert run(first, exe).stdout == "18\n21\n"
        (root / "fail").unlink()
        a("jor kra", False, False)
        exe.write_bytes(b"user data")
        a("jor kra", ok=False)
        assert exe.read_bytes() == b"user data"
        exe.unlink()
        (first / ".school.jaba-build").unlink()
        a("jor kra", False, False)
        lib = first / "vendor/mathlib"
        (lib / "src").mkdir(parents=True)
        (lib / "jaba.toml").write_text('[package]\nname="mathlib"\nversion="1.0.0"\ncompiler="0.3.0-dev"\nentry="src/lib.jaba"\n')
        leaf = lib / "src/lib.jaba"
        leaf.write_text("ښکاره برخه mathlib\nښکاره کار_وکړه value()\n    42\n")
        entry.write_text("راوړه mathlib\nوليکه(mathlib.value())\n")
        run(first, cli, "shamil_ka", "mathlib", "--path", "vendor/mathlib")
        a("jor kra --locked", False, False)
        a("jor kra --locked", True, True)
        leaf.write_text(leaf.read_text().replace("42", "99"))
        assert "J6025" in a("jor kra --locked", ok=False)["error"]
        run(first, cli, "taza_ka", "--offline")
        a("jor kra --locked", False, False)
        assert run(first, exe).stdout == run(first, cli, "wachalawa", "--locked").stdout == "99\n"
        b("wagora", True)
        a("wachalawa", ok=False)
    with session(first, binary, env) as fresh:
        fresh("jor kra --locked", False, False)
    print(checks, "project session requests and clean comparisons passed")
