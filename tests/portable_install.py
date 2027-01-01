"""Run against a trusted read-only kit with host build tools already installed."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

kit = Path(sys.argv[1]).resolve(strict=True)
manifest = kit / "jaba-kit.json"
digest = hashlib.sha256(manifest.read_bytes()).hexdigest()
info = json.loads(manifest.read_bytes())
manager = kit / "scripts/kit_manager.py"
cli = kit / "bin" / ("jaba.exe" if os.name == "nt" else "jaba")
with tempfile.TemporaryDirectory(prefix="ژبه ") as folder:
    home = Path(folder)
    command = [sys.executable, manager, "--store", home / "private"]

    def run(*args, cwd=home):
        result = subprocess.run(args, cwd=cwd, capture_output=True, timeout=90)
        assert result.returncode == 0, (args, result.stderr)
        return result.stdout.decode().strip()

    status = json.loads(run(cli, "halat", "--native", "--json"))
    assert status["native_build"] and status["revision"] == info["revision"]
    run(cli, "naway", "salam")
    project = home / "salam"
    source = project / "src/main.jaba"
    unchanged = source.read_bytes()
    run(cli, "wagora", "--offline", cwd=project)
    assert run(cli, "wachalawa", cwd=project) == "سلام دنيا"
    install = [kit, "--sha256", digest]
    preview = json.loads(run(*command, "--preview", "install", *install))
    assert preview["select"] and not (home / "private/state.json").exists()
    run(*command, "install", *install)
    copy = home / "private" / info["id"]
    assert run(*command, "run", "--", "--version") == "Jaba " + info["compiler"]
    lost = copy / "guide/index.html"
    lost.unlink()
    assert json.loads(run(*command, "--preview", "repair", *install))["missing"] == ["guide/index.html"]
    assert not lost.exists()
    run(*command, "repair", *install)
    assert lost.read_bytes() == (kit / "guide/index.html").read_bytes()
    if len(sys.argv) == 3:
        second = Path(sys.argv[2]).resolve(strict=True)
        record = second / manifest.name
        other = json.loads(record.read_bytes())
        run(*command, "update", second, "--sha256", hashlib.sha256(record.read_bytes()).hexdigest())
        assert run(*command, "run", "--", "--version") == "Jaba " + other["compiler"]
        assert run(*command, "run", "--", "wachalawa", cwd=project) == "سلام دنيا"
        run(*command, "rollback")
        run(*command, "uninstall", other["id"])
    assert run(*command, "run", "--", "wachalawa", cwd=project) == "سلام دنيا"
    run(*command, "uninstall", info["id"])
    assert not copy.exists() and source.read_bytes() == unchanged
    run(sys.executable, kit / "scripts/kit.py", "verify", kit, "--sha256", digest)
    print("Native project, private selection, repair and removal passed", kit, flush=True)
