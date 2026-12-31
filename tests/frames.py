"""Validate the local model and both missing and zero marks through real Jaba calls."""
from importlib.metadata import distribution
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess as sp
import sys
import tempfile
import venv

from onnxruntime.datasets import get_example

repo = Path(__file__).resolve().parents[1]
cli = Path(sys.argv[1]).resolve()
rows = json.loads((repo / "examples/roster/storage/expected.json").read_text())
wheel = distribution("onnxruntime")
source = Path(get_example("mul_1.onnx")).resolve()
installed = [p for p in wheel.files if Path(p.locate()).resolve() == source]
assert len(installed) == 1, source
notices = [p for p in wheel.files if p.name.lower() in ("license", "license.txt", "license.md")]
assert any("MIT License" in p.read_text() or "Permission is hereby granted" in p.read_text()
           for p in notices), notices
print("Local provider fixture", wheel.version, installed[0], notices, flush=True)


def run(*args, status=0, env=None):
    p = sp.run(["./frames", *args], cwd=root, timeout=20, env=env,
               text=True, capture_output=True)
    assert (p.returncode, p.stderr) == (status, ""), (args, p)
    return p.stdout.strip()


def summarize(batch, status=0):
    path = root / "ټولګی 1.json"
    path.write_text(json.dumps(batch, ensure_ascii=False))
    return run("summary", path.name, status=status)


for flags in ([], ["--release"]):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp) / "frames project"
        shutil.copytree(repo / "examples/frames", root)
        sp.run([cli, "jor", "kra", "--offline", *flags, "-o", "frames"],
               cwd=root, check=True, timeout=60)
        for batch in [rows, [], rows[1::2], rows[:1], rows + [dict(rows[0], id=8, mark=5)]]:
            marks = [r["mark"] for r in batch if r["mark"] is not None]
            expected = dict(pupils=len(batch), total=sum(marks), graded=len(marks),
                            absent=sum(r["state"] == "غيرحاضر" for r in batch),
                            pending=sum(r["state"] == "بې_نمرې" for r in batch),
                            mean=statistics.mean(marks) if marks else None,
                            median=statistics.median(marks) if marks else None)
            assert json.loads(summarize(batch)) == expected
        for bad in [[{}], rows * 2, [dict(rows[0], mark=True)],
                    [dict(rows[0], mark=None)], [dict(rows[1], mark=0)]]:
            assert "قطار" in summarize(bad, status=1)
        assert run("model").splitlines() == ["0", "1", "4", "9", "6400", "10000", "سم"]
        assert "[3, 2]" in run("shape", status=1)
        venv.EnvBuilder(with_pip=False).create(root / "empty")
        env = dict(os.environ, PATH=str(root / "empty/bin"))
        missing = run("model", status=1, env=env)
        assert "onnxruntime" in missing or "numpy" in missing
        assert "pandas" in run("summary", "ټولګی 1.json", status=1, env=env)
        print("Nullable marks, statistics, shape and offline inference passed", flags, flush=True)
