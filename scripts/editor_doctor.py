"""Inspect a local Jaba installation without reading source or executing a project."""

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


def inspect(folder, compiler):
    root = next(
        (
            p
            for p in (folder, *folder.parents)
            if not (p / "jaba.toml").is_symlink() and (p / "jaba.toml").is_file()
        ),
        None,
    )
    info = {
        "mode": "project" if root else "single file",
        "root": str(root or folder),
        "ok": False,
    }
    if compiler and not Path(compiler).is_absolute():
        info["error"] = "Use an absolute compiler path."
        return info
    binary = compiler or shutil.which(
        "jaba", path=os.pathsep.join(p for p in os.get_exec_path() if os.path.isabs(p))
    )
    if not binary:
        info["error"] = "Install Jaba on PATH, then run jaba --version."
        return info
    info["compiler"] = str(Path(binary).resolve())
    try:
        with tempfile.TemporaryDirectory() as tmp:
            v = subprocess.check_output(
                [info["compiler"], "--version"],
                cwd=tmp,
                stderr=subprocess.DEVNULL,
                text=True,
                timeout=5,
            )
            if not v.startswith("Jaba "):
                info["error"] = "Unexpected compiler version."
                return info
            info["version"] = v.strip()
            data = b""
            for number, method in enumerate(("initialize", "shutdown", "exit")):
                request = {"jsonrpc": "2.0", "method": method, "params": {}}
                if method != "exit":
                    request["id"] = number
                body = json.dumps(request).encode()
                data += f"Content-Length: {len(body)}\r\n\r\n".encode() + body
            reply = subprocess.check_output(
                [info["compiler"], "khidmatgar"],
                cwd=tmp,
                input=data,
                stderr=subprocess.DEVNULL,
                timeout=5,
            )
            header, content = reply.split(b"\r\n\r\n", 1)
            packet = json.loads(content[: int(header.split(b":", 1)[1])])
            info["capabilities"] = sorted(packet["result"]["capabilities"])
            info["ok"] = True
    except (
        subprocess.SubprocessError,
        OSError,
        ValueError,
        KeyError,
        IndexError,
    ) as err:
        info["error"] = (
            type(err).__name__ + " during compiler or language server startup"
        )
    return info


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("folder", type=Path, nargs="?", default=Path.cwd())
    args.add_argument("--compiler", help="Absolute trusted executable")
    args.add_argument(
        "--show-paths",
        action="store_true",
        help="Include machine-specific paths for local use",
    )
    opts = args.parse_args()
    report = inspect(opts.folder.resolve(), opts.compiler)
    if not opts.show_paths:
        for key in ("root", "compiler"):
            report.pop(key, None)
    print(json.dumps(report, ensure_ascii=False, indent=2))
    sys.exit(0 if report["ok"] else 1)
