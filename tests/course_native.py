"""Exercise the downloaded workbook projects in fresh directories on Linux."""

from contextlib import closing
import http.client
import json
from pathlib import Path
import socket
import sqlite3
import subprocess
import sys
import tempfile
import time
from zipfile import ZipFile

root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root / "course"))
from lessons import lessons

cli = Path(sys.argv[1]).resolve(strict=True)


def network(folder, expected):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        host, port = sock.getsockname()
    with subprocess.Popen(["./lesson", f"{host}:{port}"], cwd=folder,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE) as server:
        try:
            for _ in range(200):
                with closing(http.client.HTTPConnection(host, port, timeout=2)) as client:
                    try:
                        client.request("GET", "/marks")
                    except ConnectionRefusedError:
                        if server.poll() is not None:
                            raise AssertionError(server.communicate())
                        time.sleep(.025)
                        continue
                    response = client.getresponse()
                    assert response.status == int(expected)
                    if response.status == 200:
                        assert json.loads(response.read()) == [0, 80]
                    out, err = server.communicate(timeout=5)
                    assert not err and server.returncode == 0
                    return out.decode()
            raise AssertionError("practice endpoint unavailable")
        finally:
            if server.poll() is None:
                server.kill()
                server.wait()


def check(path, lesson, solved, expected):
    with tempfile.TemporaryDirectory(prefix="سبق ") as d, ZipFile(path) as z:
        assert z.read("practice/LICENSE.txt") == (root / "LICENSE").read_bytes()
        files = {"LICENSE.txt", "src/main.jaba", "jaba.toml", "stdin.txt"}
        files.update(("src/" if f.endswith(".jaba") else "") + f for f in lesson.files)
        assert sorted(z.namelist()) == sorted("practice/" + name for name in files)
        folder = Path(d)
        for name in files:
            dest = folder / name
            dest.parent.mkdir(exist_ok=True)
            dest.write_bytes(z.read("practice/" + name))
        assert (folder / "src/main.jaba").read_text() == lesson.source(solved)
        p = subprocess.run([cli, "wagora", "--offline", "--diagnostics=machine"],
                           cwd=folder, timeout=15, capture_output=True)
        if expected.startswith("J"):
            assert p.returncode == 1 and json.loads(p.stderr.splitlines()[0])["code"] == expected, p
            return
        assert p.returncode == 0, p.stderr.decode()
        subprocess.run([cli, "jor", "kra", "--offline", "-o", "lesson"],
                       cwd=folder, check=True, timeout=45, stdout=subprocess.DEVNULL)
        for _ in range(2 if lesson.host == "sqlite" else 1):
            if lesson.host == "http":
                actual = network(folder, expected)
            else:
                actual = subprocess.check_output(["./lesson"], input=(folder / "stdin.txt").read_bytes(),
                                                 cwd=folder, timeout=8).decode()
            assert actual == expected + "\n", (lesson.key, actual, expected)
        if lesson.host == "sqlite":
            with closing(sqlite3.connect(folder / "ټولګی.db")) as db:
                assert db.execute("SELECT * FROM marks").fetchall() == [(7, 80)]


if len(sys.argv) == 3:
    lesson = next(lesson for lesson in lessons if lesson.key == "register")
    check(Path(sys.argv[2]), lesson, True, "100")
    print("S7 exported browser project produced the same 100 natively")
else:
    for lesson in lessons:
        for kind, solved in (("start", False), ("solution", True)):
            path = root / "dist/playground/course" / f"{lesson.key}-{kind}.zip"
            check(path, lesson, solved, lesson.output if solved else lesson.observed)
        print(lesson.key, "native starter and solution passed", flush=True)
