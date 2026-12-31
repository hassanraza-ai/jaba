"""Build the native register in a disposable directory and reopen across processes."""
from contextlib import closing
import http.client
import json
from pathlib import Path
import shutil
import socket
import sqlite3
import subprocess as sp
import tempfile
import time

from catalog_cases import cli

example = Path(__file__).resolve().parents[1] / "examples/roster/storage"
expected = json.loads((example / "expected.json").read_text())


def run(*args, status=0):
    p = sp.run(["./roster", *args], cwd=root, capture_output=True, text=True, timeout=6)
    assert (p.returncode, p.stderr) == (status, ""), (args, p)
    return p.stdout.strip()


def report():
    size = int(run("export"))
    data = (root / "report.json").read_bytes()
    assert len(data) == size
    return data


def request(method, path, status):
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        host, port = s.getsockname()
    with sp.Popen(["./roster", "serve", f"{host}:{port}"], cwd=root,
                  stdout=sp.PIPE, stderr=sp.PIPE, text=True) as server:
        try:
            for _ in range(150):
                client = http.client.HTTPConnection(host, port, timeout=2)
                try:
                    if method == "partial":
                        client.connect()
                        client.sock.sendall(b"GET /report HTTP/1.1\r\n")
                        client.sock.shutdown(socket.SHUT_WR)
                        with closing(client):
                            response = http.client.HTTPResponse(client.sock)
                            response.begin()
                            assert response.status == 400
                            assert json.loads(response.read()) == {"status": 400}
                        assert server.communicate(timeout=4) == ("400\n", "")
                        assert server.returncode == 0
                        return
                    client.request(method, path)
                    break
                except ConnectionRefusedError:
                    client.close()
                    if server.poll() is not None:
                        raise AssertionError(server.communicate())
                    time.sleep(0.02)
            else:
                raise AssertionError("loopback listener did not start")
            with closing(client):
                response = client.getresponse()
                assert response.status == status
                body = json.loads(response.read())
                if path == "/health":
                    assert body is True
                else:
                    assert body == (expected if status == 200 else {"status": status})
            assert server.communicate(timeout=4) == (f"{status}\n", "")
            assert server.returncode == 0
        finally:
            if server.poll() is None:
                server.kill()
                server.wait()


for flags in ([], ["--release"]):
    with tempfile.TemporaryDirectory(prefix="ټولګی ") as d:
        root = Path(d) / "class register"
        shutil.copytree(example, root)
        db = root / "class.db"
        csv = root / "بدلون.csv"
        sp.run([cli, "jor", "kra", "--offline", *flags, "-o", "roster"],
               cwd=root, check=True, timeout=50)
        assert "import" in run(status=1)
        run("export", status=1)
        csv.write_text("۱,حسن,حاضر,۰\n2,عمر,حاضر,101\n")
        run("import", csv.name, status=1)
        assert not db.exists() and not (root / "report.json").exists()
        assert run("import", "register.csv") == "4"
        before = report()
        assert json.loads(before) == expected
        for _ in range(2):
            assert run("import", "register.csv") == "4"
            assert report() == before
        for bad in ["", "1,الف,حاضر,1\n۱,ب,حاضر,0", "0,الف,غيرحاضر,",
                    "1, ,حاضر,1", "1,الف,حاضر,", "1,حسن,غيرحاضر,0",
                    "3,الف,بې_نمرې,2", "2,عمر,حاضر,۱2", "1,عمر,ناسم,0",
                    "1,الف,حاضر,1,extra", "1,الف", '3,"open,حاضر,4']:
            csv.write_text(bad)
            run("import", csv.name, status=1)
            assert report() == before, bad
        with closing(sqlite3.connect(db)) as conn:
            assert conn.execute("PRAGMA user_version").fetchone() == (1,)
            assert conn.execute("SELECT count(*), count(mark), avg(mark) FROM pupils").fetchone() == (4, 2, 40.0)
            conn.execute("""CREATE TRIGGER fail_second BEFORE INSERT ON pupils
                            WHEN NEW.id=7 BEGIN SELECT RAISE(ABORT,'fixture'); END""")
        csv.write_text("1,حسن,حاضر,100\n7,New,حاضر,88\n")
        assert "SQL قطار 2" in run("import", csv.name, status=1)
        assert report() == before
        original = db.read_bytes()
        for method, path, status in [("GET", "/report", 200), ("GET", "/health", 200),
                                     ("GET", "/report?class=1", 200), ("GET", "/bad", 404),
                                     ("POST", "/report", 405), ("partial", "/report", 400)]:
            request(method, path, status)
        run("serve", "0.0.0.0:0", status=1)
        assert db.read_bytes() == original
        csv.write_text("1,حسن,حاضر,100\n")
        assert run("import", csv.name) == "1"
        assert json.loads(report()) == [dict(expected[0], mark=100), *expected[1:]]
        print("Register import, two reopens, rollback, export and read-only HTTP passed", flags, flush=True)
