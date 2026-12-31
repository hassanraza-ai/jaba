"""Build template projects from two independent, offline workspaces."""
import http.client
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time

cli = Path(sys.argv[1]).resolve(strict=True)


def run(folder, *args, status=0):
    result = subprocess.run([cli, *args], cwd=folder, capture_output=True, timeout=60,
                            text=True, encoding="utf-8", env=env)
    assert result.returncode == status, (args, result)
    return result.stdout


def service(exe):
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        host, port = probe.getsockname()
    with subprocess.Popen([exe, f"{host}:{port}"], cwd=exe.parent, env=env,
                          text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as proc:
        try:
            for _ in range(200):
                client = http.client.HTTPConnection(host, port, timeout=3)
                try:
                    client.request("GET", "/hello")
                    response = client.getresponse()
                    assert response.status == 200 and response.read() == b"[1]"
                    break
                except ConnectionRefusedError:
                    time.sleep(0.01)
                finally:
                    client.close()
            else:
                raise AssertionError("No service on loopback")
            assert proc.communicate(timeout=10) == ("200\n", "")
            assert proc.returncode == 0
        finally:
            if proc.poll() is None:
                proc.kill()


def build(parent):
    parent.mkdir()
    run(parent, "naway", "bad", "--template", "../unknown", status=2)
    assert not (parent / "bad").exists()
    results = {}
    for kind in ("minimal", "school", "test", "service"):
        run(parent, "نوی", kind, "--template", kind)
        project = parent / kind
        if kind == "minimal":
            run(project, "naway", "numbers", "--template", "library")
            run(project, "shamil_ka", "numbers", "--path", "numbers", "--version", "^0.1")
            (project / "src/main.jaba").write_text("راوړه numbers\nوليکه(numbers.value())\n")
        run(project, "taza_ka", "--offline")
        flags = ["--locked", "--offline"]
        run(project, "wagora", *flags)
        if kind in ("test", "school"):
            run(project, "wazmoya", *flags)
        run(project, "jor", "kra", *flags, "--release", "-o", "sample")
        exe = project / "sample"
        if kind == "service":
            service(exe)
        else:
            outcome = subprocess.check_output([exe], cwd=project, env=env, timeout=10)
            expected = {"minimal": "42\n", "school": "18\n20\n", "test": "سلام دنيا\n"}
            assert outcome.decode() == expected[kind], outcome
        results[kind] = {path.relative_to(project): path.read_bytes()
                         for path in project.rglob("*") if path.is_file()
                         and path.suffix in (".toml", ".lock", ".jaba", ".stdout")}
        results[kind]["binary"] = exe.read_bytes()
        assert os.fsencode(project) not in results[kind]["binary"], kind
        run(parent, "naway", kind, "--template", "library", status=2)
        assert not (project / "src/lib.jaba").exists()
    return results


with tempfile.TemporaryDirectory(prefix="Jaba ښوونځے ") as tmp:
    root = Path(tmp)
    env = dict(os.environ, JABA_CACHE=str(root / "cache"), JABA_REGISTRY=str(root / "empty"))
    env.pop("JABA_TOKEN", None)
    first = build(root / "يو")
    second = build(root / "دوه")
    for kind, entries in first.items():
        assert entries.keys() == second[kind].keys()
        for key, value in entries.items():
            assert value == second[kind][key], (kind, key)
    print("Five offline templates, locked library, service and independent builds passed")
