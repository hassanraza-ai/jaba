"""Validate the compiled ledger, workbook and a cancellable foreground job."""
from decimal import Decimal, ROUND_HALF_EVEN
from pathlib import Path
import shutil
import subprocess as sp
import sys
import tempfile

from openpyxl import load_workbook

repo = Path(__file__).resolve().parents[1]
cli = Path(sys.argv[1]).resolve()


def run(*args, status=0):
    p = sp.run(args, cwd=root, text=True, capture_output=True, timeout=25)
    assert (p.returncode, p.stderr) == (status, ""), (args, p)
    return p.stdout.strip()


for flags in ([], ["--release"]):
    with tempfile.TemporaryDirectory(prefix="پيسې ") as folder:
        root = Path(folder) / "زما حساب"
        shutil.copytree(repo / "examples/ledger", root)
        sp.run([cli, "jor", "kra", "--offline", *flags, "-o", "ledger"],
               cwd=root, check=True, timeout=60)
        txt = root / "د نن.txt"
        txt.write_bytes((root / "entries.txt").read_bytes())
        path = root / "زما حساب.xlsx"
        entries = [int(Decimal(x).quantize(Decimal(".01"), rounding=ROUND_HALF_EVEN) * 100)
                   for x in txt.read_text().splitlines()]
        assert entries == [100, 102, -2, 0, 1234]
        for action in ("write", "check"):
            assert run("./ledger", action, txt, path) == "ټول — 14.34"
        before = path.read_bytes()
        run("./ledger", "write", txt, path, status=1)
        assert path.read_bytes() == before
        book = load_workbook(path)
        sheet = book.active
        assert sheet.sheet_view.rightToLeft
        assert [row[1:] for row in list(sheet.values)[1:]] == [
            (v, sum(entries[:i])) for i, v in enumerate(entries, 1)]
        sheet["B2"] = 101
        book.save(path)
        assert "قطار 1" in run("./ledger", "check", txt, path, status=1)
        sheet["B2"] = "=100"
        book.save(path)
        book.close()
        assert "قطار 1" in run("./ledger", "check", txt, path, status=1)
        future = root / "سبا.xlsx"
        start = [sys.executable, "schedule.py"]
        with sp.Popen([*start, "2099-01-01T00:00:00+00:00", "Asia/Karachi", txt, future],
                      cwd=root, stdout=sp.PIPE, stderr=sp.PIPE, text=True) as job:
            try:
                assert job.stdout.readline().strip() == "2099-01-01T05:00:00+05:00"
                job.terminate()
                assert job.communicate(timeout=5) == ("", "")
                assert job.returncode == 130
            finally:
                if job.poll() is None:
                    job.kill()
        assert not future.exists()
        output = run(*start, "2024-03-10T07:00:00+00:00", "America/New_York", txt, future)
        assert output.splitlines() == ["2024-03-10T03:00:00-04:00", "ټول — 14.34"]
        assert run("./ledger", "check", txt, future) == "ټول — 14.34"
        for data in ["1۲.00", "1.0000001", "1000000.01", "1.0\n\n2.0"]:
            txt.write_text(data)
            run("./ledger", "write", txt, "bad.xlsx", status=1)
            assert not (root / "bad.xlsx").exists()
        print("Exact entries, totals, tamper rejection, timezone and cancellation passed", flags, flush=True)
