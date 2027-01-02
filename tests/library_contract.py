"""Run every portable catalog operation in isolation from user projects and files."""
import json
import os
from pathlib import Path
import subprocess as sp
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from catalog_matrix import catalog
from library_cases import portable


def run(cli, entries):
    rows = sp.check_output([cli, "kitabtoon"], encoding="utf-8", timeout=20).splitlines()
    assert len(rows) == len(entries), (len(rows), len(entries))
    with tempfile.TemporaryDirectory(prefix="Jaba-P4-") as tmp:
        project = Path(tmp)
        (project / "src").mkdir()
        (project / "jaba.toml").write_bytes((ROOT / "examples/roster/jaba.toml").read_bytes())
        source = project / "src/main.jaba"
        for item, sig in zip(entries, rows, strict=True):
            name = item["module"] + "." + item["name"]
            assert sig.startswith(name + "(") and sig.endswith("  " + item["roman"]), sig
            source.write_text(f'راوړه {item["module"]}\nوليکه({name}(1,2,3,4,5))\n', encoding="utf-8")
            p = sp.run([cli, "wagora", "--diagnostics=machine"], cwd=project, timeout=15,
                       capture_output=True, encoding="utf-8")
            assert p.returncode == 1, (item, p)
            error = json.loads(p.stderr.splitlines()[0])
            assert error["code"] == "J2008" and error["line"] == 2 and sig in error["suggestions"], (name, error)
        print(len(rows), "resolved calls rejected extra arguments and suggested their signature", flush=True)
        work = project / "empty"
        work.mkdir()
        total = 0
        for name, text, expected in portable(entries):
            source.write_text(text, encoding="utf-8")
            app = project / (name + (".exe" if os.name == "nt" else ""))
            sp.run([cli, "jor", "kra", "--release", "-o", app], cwd=project, check=True, timeout=120)
            result = sp.run([app], cwd=work, input="مريم\n", encoding="utf-8", capture_output=True,
                            timeout=30, check=True)
            assert not result.stderr and not list(work.iterdir()), (name, result)
            for (op, want), got in zip(expected, result.stdout.splitlines(), strict=True):
                assert got == want, (op, got, want)
            total += len(expected)
        print(total, "portable contract assertions passed")


if __name__ == "__main__":
    run(Path(sys.argv[1]).resolve(strict=True), catalog()["entries"])
