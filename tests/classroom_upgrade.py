"""S8. Exercise the real v0.6 classroom, a separate roster and a restored backup."""

from contextlib import closing
from hashlib import file_digest
import http.client
import json
from pathlib import Path
import shutil
import socket
import sqlite3
import subprocess
import sys
import tarfile
import tempfile
import time


repo = Path(__file__).resolve().parents[1]
cli, archive = (Path(x).resolve(strict=True) for x in sys.argv[1:])
tool = repo / "scripts/classroom_upgrade.py"
digest = "42c1eec9a93121457f4acc26d74852e532e88f211add136bfdd906fa91805b69"


def run(folder, *args, status=0):
    result = subprocess.run(args, cwd=folder, capture_output=True, timeout=60,
                            env={"HOME": str(folder.parent), "PATH": "/usr/bin:/bin",
                                 "LANG": "C.UTF-8"})
    assert result.returncode == status, (args, result)
    return result.stdout


def classroom(folder):
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        host, port = probe.getsockname()
    with subprocess.Popen(["./classroom", "scores.db", f"{host}:{port}"], cwd=folder,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE) as server:
        try:
            for _ in range(250):
                with closing(http.client.HTTPConnection(host, port, timeout=3)) as client:
                    try:
                        client.request("GET", "/scores")
                    except ConnectionRefusedError:
                        if server.poll() is not None:
                            raise AssertionError(server.communicate())
                        time.sleep(0.02)
                        continue
                    response = client.getresponse()
                    assert response.status == 200
                    data = json.loads(response.read())
                    out, err = server.communicate(timeout=10)
                    assert server.returncode == 0 and not err and out.endswith(b"200\n")
                    return data
            raise AssertionError("classroom did not serve the report")
        finally:
            if server.poll() is None:
                server.kill()
                server.wait()


def scores(path):
    with closing(sqlite3.connect(path.as_uri() + "?mode=ro", uri=True)) as db:
        assert db.execute("PRAGMA integrity_check").fetchall() == [("ok",)]
        return db.execute("SELECT name,mark FROM scores ORDER BY name").fetchall()


with tempfile.TemporaryDirectory(prefix="ښوونځی S8 ") as tmp:
    root = Path(tmp)
    with archive.open("rb") as stream:
        if file_digest(stream, "sha256").hexdigest() != digest:
            sys.exit("Use the original published Linux v0.6.0 archive")
    with tarfile.open(archive) as package:
        package.extractall(root, filter="data")
    kit = root / "jaba-0.6.0-linux-x86_64"
    old = kit / "bin/jaba"
    assert old.read_bytes() != cli.read_bytes()
    original = root / "original"
    shutil.copytree(kit / "examples/classroom", original)
    with (original / "register.csv").open("a", encoding="utf-8") as file:
        file.write('"مريم, ""M""",0\n')
    run(original, old, "taza_ka", "--offline")
    flags = ["--offline", "--locked", "--release", "-o", "classroom"]
    run(original, old, "jor", "kra", *flags)
    expected = [{"name": "حسن", "mark": 12}]
    assert classroom(original) == expected
    reference = sorted([("حسن", 12), ("عمر", 15), ("بشير", 12), ('مريم, "M"', 0)])
    assert scores(original / "scores.db") == reference
    backup = root / "backup"
    generated = shutil.ignore_patterns("classroom", ".classroom.jaba-build", "target")
    shutil.copytree(original, backup, ignore=generated)
    snapshot = {p.relative_to(backup): p.read_bytes() for p in backup.rglob("*") if p.is_file()}
    working = root / "copy"
    shutil.copytree(backup, working)
    run(working, cli, "jor", "kra", *flags)
    assert classroom(working) == expected
    assert scores(working / "scores.db") == reference
    baseline = (working / "scores.db").read_bytes()
    destination = root / "نوی register"
    shutil.copytree(repo / "examples/roster/storage", destination)
    mapping = working / "ids.csv"
    valid = 'حسن,93\nعمر,7\nبشير,10\n"مريم, ""M""",77\n'
    output = destination / "upgrade.csv"

    def upgrade(*args, status=0):
        return run(working, sys.executable, tool, "scores.db", mapping, *args, status=status)

    for bad in [valid.replace("93", "0"), valid.replace("93", "07"),
                valid.replace("حسن", "عمر"), valid.replace("حسن", "غلط"),
                valid.replace("عمر,7\n", ""), valid.replace("93", str(2**63))]:
        mapping.write_text(bad)
        upgrade("--write-new", output, status=1)
        assert not output.exists()
    mapping.write_text(valid)
    for change in ["UPDATE scores SET mark=NULL WHERE name='عمر'",
                   "CREATE TABLE extra(note TEXT)"]:
        shutil.copyfile(working / "scores.db", working / "invalid.db")
        with closing(sqlite3.connect(working / "invalid.db")) as db:
            db.execute(change)
            db.commit()
        run(working, sys.executable, tool, "invalid.db", mapping, "--write-new",
            output, status=1)
        assert not output.exists()
    preview = json.loads(upgrade())
    assert [row["id"] for row in preview] == [7, 10, 77, 93]
    assert sorted((row["name"], row["mark"]) for row in preview) == reference
    assert all(row["state"] == "حاضر" for row in preview)
    assert not output.exists()
    upgrade("--write-new", output)
    upgrade("--write-new", output, status=1)
    upgrade("--write-new", "scores.db", status=1)
    run(destination, cli, "jor", "kra", "--offline", "--release", "-o", "roster")
    for _ in range(2):
        assert run(destination, "./roster", "import", output.name) == b"4\n"
        run(destination, "./roster", "export")
        report = destination / "report.json"
        assert json.loads(report.read_bytes()) == preview
        assert upgrade("--check-report", report) == b"Verified 4 rows\n"
    report.write_text("[]")
    upgrade("--check-report", report, status=1)
    assert (working / "scores.db").read_bytes() == baseline

    # Rebuild from the old kit. Omit Hassan from the input, so the endpoint
    # can only return his mark if the restored database actually retained it.
    restored = root / "restored"
    shutil.copytree(backup, restored)
    assert (restored / "scores.db").read_bytes() == snapshot[Path("scores.db")]
    (restored / "register.csv").write_text("عمر,15\n")
    run(restored, old, "jor", "kra", *flags)
    assert classroom(restored) == expected
    assert scores(restored / "scores.db") == reference
    for folder in (original, backup):
        for name, content in snapshot.items():
            assert (folder / name).read_bytes() == content, name
    print("S8 passed. Old and new classroom reports, 4 IDs, 2 imports, "
          "invalid maps, overwrite guards, report mismatch and old-kit restore.")
