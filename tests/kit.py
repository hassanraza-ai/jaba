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
    selected = shutil.which(binary, path=clean["PATH"])
    assert selected and (copy / "bin" / binary).samefile(selected), (selected, copy)
    info = json.loads(execute(sys.executable, doctor, "--native", "--show-paths").stdout)
    assert info["native_build"] and info["server_version"] == "0.6.0"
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
    (home/"hidden").rename(runtime)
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
