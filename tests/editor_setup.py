"""Exercise the installed CLI against disposable editor profiles only."""
import json
from pathlib import Path
import os
import subprocess
import sys
import tempfile

cli = Path(sys.argv[1]).resolve(strict=True)


def run(*args, fail=False, cmd="editor"):
    p = subprocess.run([cli, cmd, *args], cwd=work, env=env, capture_output=True,
                       timeout=20, encoding="utf-8")
    assert p.returncode == (2 if fail else 0), (args, p)
    return p.stdout


with tempfile.TemporaryDirectory(prefix="Jaba اېډيټر ") as tmp:
    work = Path(tmp).resolve()
    env = {**os.environ, **{k: str(work) for k in (
        "HOME", "USERPROFILE", "LOCALAPPDATA", "APPDATA", "XDG_CONFIG_HOME")}}
    editor = work / ("nvim.exe" if os.name == "nt" else "nvim")
    tools = work / "tools"
    tools.mkdir()
    editor = tools / editor.name
    editor.write_bytes(b"#!/bin/sh\ntouch UNEXPECTED\n")
    editor.chmod(0o755)
    env["PATH"] = str(tools)
    raw = run("--json")
    assert raw == run("--json", cmd="اېډيټر") and str(work) not in raw
    clients = {row["id"]: row for row in json.loads(raw)["editors"]}
    assert clients["neovim"]["on_path"] and not clients["helix"]["on_path"]
    assert not (work / "UNEXPECTED").exists()
    run("vscode", "--connect", fail=True)
    run("../untrusted", "--connect", fail=True)
    assert set(work.iterdir()) == {tools}
    env["XDG_DATA_HOME"] = str(work / "data")
    if os.name == "nt":
        entry = work / "Programs/Microsoft VS Code/Code.exe"
    elif sys.platform == "darwin":
        entry = work / "Applications/Visual Studio Code.app/Contents/Info.plist"
    else:
        entry = work / "data/applications/code.desktop"
    entry.parent.mkdir(parents=True)
    entry.write_bytes(b"[Desktop Entry]\nExec=touch UNEXPECTED\n")
    report = run("--json")
    client = next(c for c in json.loads(report)["editors"] if c["id"] == "vscode")
    assert client["desktop_entry"] and not client["on_path"] and not client["connect"]
    assert str(work) not in report and not (work / "UNEXPECTED").exists()
    inspected=run("--inspect", "neovim", editor)
    assert json.loads(inspected)["executable"] and str(work) not in inspected
    run("--inspect", "neovim", "tools/nvim", fail=True)
    run("--inspect", "neovim", work / "missing", fail=True)
    assert not (work / "UNEXPECTED").exists()
    for client in ["neovim", "helix", "vim", "emacs", "sublime"]:
        preview = run(client)
        paths = [Path(line) for line in preview.splitlines()[:-1]]
        assert paths and all(p.is_relative_to(work) and not p.exists() for p in paths)
        user = paths[-1]
        user.parent.mkdir(exist_ok=True, parents=True)
        user.write_bytes(b"unrelated settings")
        run(client, "--connect", fail=True)
        run(client, "--disconnect", fail=True)
        assert user.read_bytes() == b"unrelated settings" and all(not p.exists() for p in paths[:-1])
        user.unlink()
        run(client, "--connect")
        original = [p.read_bytes() for p in paths]
        run(client, "--connect")
        user.write_bytes(b"edited settings")
        run(client, "--disconnect", fail=True)
        assert all(p.exists() for p in paths) and user.read_bytes() == b"edited settings"
        user.write_bytes(original[-1])
        run(client, "--disconnect")
        assert all(not p.exists() for p in paths)
        if os.name != "nt":
            user.symlink_to(work / "missing")
            run(client, "--connect", fail=True)
            assert user.is_symlink() and not user.exists()
            user.unlink()
    assert not list(work.rglob(".jaba-editor-v1"))
    print("Discovery, previews, repeated connection, edits, collisions and removal passed")
