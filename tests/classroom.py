"""A real compiled CSV → SQLite → HTTP application, with rollback."""
import http.client
import json
import shutil
import socket
import sqlite3
import subprocess as sp
import tempfile
import time
from pathlib import Path
from catalog_cases import cli

example = Path(__file__).resolve().parents[1] / "examples/classroom"
with tempfile.TemporaryDirectory() as d:
    root = Path(d) / "classroom"
    shutil.copytree(example, root)
    csv = root / "register.csv"
    original = csv.read_text()
    for flags in ([], ["--release"]):
        sp.run([cli, "jor", "kra", *flags, "-o", "server"], cwd=root, check=True, timeout=40)
        db = root / f"ټولګی {len(flags)}.db"
        for route, status in [("/scores?name=x", 200), ("/other", 404)]:
            with socket.socket() as probe:
                probe.bind(("127.0.0.1", 0))
                host, port = probe.getsockname()
            cmd = ["./server", db, f"{host}:{port}"]
            with sp.Popen(cmd, cwd=root, stdout=sp.PIPE, stderr=sp.PIPE, text=True) as p:
                line = p.stdout.readline().strip()
                assert line == "قطارونه — 3", line
                for i in range(100):
                    client = http.client.HTTPConnection(host, port, timeout=3)
                    try:
                        client.request("GET", route)
                        break
                    except ConnectionRefusedError:
                        client.close()
                        time.sleep(.01)
                response = client.getresponse()
                assert response.status == status
                assert response.getheader("Content-Type") == "application/json; charset=utf-8"
                data = json.loads(response.read())
                client.close()
                assert data == ([{"name": "حسن", "mark": 12}] if status == 200 else {"status": 404}), data
                out, err = p.communicate(timeout=10)
                assert (out, err, p.returncode) == (str(status)+"\n", "", 0)
        csv.write_text("حسن,79\nعمر,101\n")
        bad = sp.check_output(cmd, cwd=root, text=True, timeout=5)
        assert "SQL قطار 2" in bad, bad
        with sqlite3.connect(db) as connection:
            assert connection.execute("SELECT name,mark FROM scores ORDER BY rowid").fetchall() == [
                ("حسن",12),("عمر",15),("بشير",12)]
        connection.close()
        csv.write_text(original)
        print("Classroom CSV, SQLite, loopback HTTP 200/404 and rollback passed",flags,flush=True)
