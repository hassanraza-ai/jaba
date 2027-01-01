"""Verify a disposable copy of an offline kit. Never edit the supplied kit."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile

kit = Path(sys.argv[1]).resolve(strict=True)
digest = hashlib.sha256((kit / "jaba-kit.json").read_bytes()).hexdigest()
doctor = kit / "scripts/editor_doctor.py"
verify = kit / "scripts/kit.py"
windows = sys.platform == "win32"
binary = "jaba.exe" if windows else "jaba"


def execute(*args, code=0, env=None):
    proc = subprocess.run(args, cwd=home, env=env or clean, text=True, encoding="utf-8",
                          capture_output=True, timeout=65)
    assert proc.returncode == code, (args, proc)
    return proc


with tempfile.TemporaryDirectory(prefix="د ژبې بنډل ") as tmp:
    home = Path(tmp).resolve()
    copy = Path(shutil.copytree(kit, home / "ازموينه"))
    clean = {"HOME": str(home), "PYTHONUTF8": "1", "PATH": os.pathsep.join([
        str(copy / "bin"), *([os.environ["PATH"]] if windows else ["/usr/bin", "/bin"])])}
    if windows:
        for key in ("SYSTEMROOT", "TEMP", "TMP", "USERPROFILE", "INCLUDE", "LIB", "LIBPATH", "PATHEXT"):
            if key in os.environ:
                clean[key] = os.environ[key]
    command = [sys.executable, verify, "verify", copy, "--sha256", digest]
    assert digest in execute(*command).stdout
    manifest = json.loads((copy / "jaba-kit.json").read_bytes())
    version = manifest["compiler"]
    assert version in ("0.6.0", "0.12.0-beta.1", "0.12.0-beta.2")
    assert execute(copy / "bin" / binary, "--version").stdout.strip() == "Jaba " + version
    execute(sys.executable, Path(__file__).with_name("catalog_cases.py").resolve(), copy / "bin" / binary)
    if version != "0.6.0":
        assert manifest["id"] == version + "-" + manifest["host"]
        assert (copy / "BETA.md").is_file()
        assert (copy / "examples/shop/src/main.jaba").is_file()
    if version == "0.12.0-beta.2":
        for name in ("LICENSE", "LICENSING.md"):
            assert (copy / name).read_bytes() == (Path(__file__).resolve().parents[1] / name).read_bytes()
    trusted = Path(__file__).resolve().parents[1] / "scripts/kit.py"
    identify = [sys.executable, trusted, "identity", copy, "--sha256", digest,
                "--revision", manifest["revision"]]
    identity_report = execute(*identify).stdout
    runtime_key = "lib/jaba_runtime.lib" if windows else "lib/libjaba_runtime.a"
    assert str(home) not in identity_report and json.loads(identity_report) == {
        "schema": 1, "kit": manifest["id"], "revision": manifest["revision"],
        "host": manifest["host"], "compiler": version, "server": version,
        "manifest_sha256": digest, "compiler_sha256": manifest["files"]["bin/" + binary],
        "runtime_sha256": manifest["files"][runtime_key],
    }
    assert not execute(*identify[:-2], code=2).stdout
    assert not execute(*identify[:-1], manifest["revision"][:12], code=1).stdout
    wrong = manifest["revision"][:-1] + ("1" if manifest["revision"][-1] == "0" else "0")
    assert not execute(*identify[:-1], wrong, code=1).stdout
    assert not execute(*identify[:5], "0"*64, *identify[-2:], code=1).stdout
    selected = shutil.which(binary, path=clean["PATH"])
    assert selected and (copy / "bin" / binary).samefile(selected), (selected, copy)
    info = json.loads(execute(sys.executable, doctor, "--native", "--show-paths").stdout)
    assert info["native_build"] and info["server_version"] == version
    assert info["protocol"] == "LSP" and Path(info["compiler"]).samefile(selected)
    runtime = Path(info["runtime"])
    assert runtime.parent.samefile(copy / "lib"), (runtime, copy)
    report = execute(sys.executable, doctor).stdout
    assert str(home) not in report and json.loads(report)["ok"]
    if not windows:
        missing = execute(sys.executable, doctor, "--native", code=1,
                          env=dict(clean, PATH=str(copy/"bin")))
        assert "PATH" in json.loads(missing.stdout)["error"]
        unsupported = home/"old"
        unsupported.write_text('#!/bin/sh\necho "Jaba 0.1.0"\n')
        unsupported.chmod(0o700)
        old = execute(sys.executable, doctor, "--compiler", unsupported, code=1)
        assert "نسخه" in json.loads(old.stdout)["error"]
    runtime.rename(home/"hidden")
    assert "کتابتون" in execute(sys.executable, doctor, "--native", code=1).stdout
    execute(*command, code=1)
    runtime.write_bytes(b"different runtime")
    assert not execute(*identify, code=1).stdout
    runtime.unlink()
    (home/"hidden").rename(runtime)
    assert execute(*identify).stdout == identity_report
    words = copy/"share/jaba/words.txt"
    original = words.read_bytes()
    words.write_bytes(original + b"\n")
    assert "words.txt" in execute(*command, code=1).stderr
    words.write_bytes(original)
    extra = copy/"surprise"
    extra.write_text("unexpected")
    execute(*command, code=1)
    extra.unlink()
    if not windows:
        extra.symlink_to(words)
        execute(*command, code=1)
        extra.unlink()
    execute(*command[:-1], "0"*64, code=1)
    execute(*command)
    print("Clean PATH, compiler, LSP, runtime, linking, redaction and manifest checks passed")
