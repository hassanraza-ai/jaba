"""Inspect a local Jaba installation without reading source or executing a project."""

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


def inspect(folder, compiler, native=False):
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
        info["error"] = "د کمپایلر پوره لار وليکه. Use an absolute compiler path."
        return info
    # A private probe changes working directory. Drop project entries first.
    search = os.pathsep.join(p for p in os.get_exec_path() if os.path.isabs(p)
                             and Path(p).resolve() != folder
                             and not (root and Path(p).resolve().is_relative_to(root)))
    binary = compiler or shutil.which("jaba", path=search)
    if not binary:
        info["error"] = "ژبه په PATH کښې نشته. Install Jaba on PATH, then run jaba --version."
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
            if info["version"] not in ("Jaba 0.6.0", "Jaba 0.12.0-beta.1", "Jaba 0.12.0-beta.2"):
                info["error"] = "د کمپایلر دا نسخه نه چلېږي. Expected Jaba 0.6.0 compatibility."
                return info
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
            server = packet["result"]["serverInfo"]
            if server["name"] != "Jaba" or "Jaba " + server["version"] != info["version"]:
                info["error"] = "د خدمتګار او کمپایلر نسخې فرق لري. Check the compiler and server pair."
                return info
            info["protocol"] = "LSP"
            info["server_version"] = server["version"]
            if native:
                check_linker(info, Path(tmp), search)
                if "error" in info:
                    return info
            info["ok"] = True
    except (
        subprocess.SubprocessError,
        OSError,
        ValueError,
        KeyError,
        IndexError,
    ) as err:
        info["error"] = (
            "کمپایلر يا خدمتګار شروع نه شو. " + type(err).__name__ + " during compiler or language server startup"
        )
    return info


def check_linker(info, tmp, paths):
    # Use the compiler's own selection and private link probe when supported.
    probe = subprocess.run([info["compiler"], "halat", "--json", "--native", "--show-paths"],
                           cwd=tmp, env=dict(os.environ, PATH=paths), capture_output=True, timeout=55)
    if probe.stdout.startswith(b"{"):
        report = json.loads(probe.stdout)
        if report["compiler"] != info["server_version"] or report["schema"] != 1:
            info["error"] = "د کمپایلر نسخه ناسمه ده. Check the installation."
            return
        info.update(driver=report["driver"], toolchain=report.get("toolchain", "host"),
                    revision=report["revision"], runtime=report["paths"]["runtime"],
                    linker=report["paths"]["driver"], native_build=report["native_build"])
        if probe.returncode or not report["ok"] or not report["native_build"]:
            info["error"] = " ".join(report["issues"]) or "Native check failed."
        return
    # Earlier Lite compilers predate halat. Never retry a failed modern probe.
    if probe.returncode == 0 or info["version"] == "Jaba 0.12.0-beta.2":
        info["error"] = "Native health report unavailable."
        return
    base = Path(info["compiler"]).parent
    archive = "jaba_runtime.lib" if os.name == "nt" else "libjaba_runtime.a"
    runtime = next((p / archive for p in (base, base.parent / "lib") if (p / archive).is_file()), None)
    if not runtime:
        info["error"] = f"د ژبې کتابتون نشته. Install the matching {archive} beside the compiler or in lib."
        return
    info["runtime"] = str(runtime.resolve())
    driver = "clang-18" if sys.platform.startswith("linux") else "clang"
    linker = shutil.which(driver, path=paths)
    if not linker:
        info["error"] = f"{driver} په PATH کښې نشته. Install {driver} and the host development tools."
        return
    info["linker"] = linker
    src = tmp / "test.jaba"
    src.write_text('وليکه("سلام")\n', encoding="utf-8")
    result = subprocess.run(
        [info["compiler"], "jor", "kra", str(src), "-o", str(tmp / "hello")],
        env={**os.environ, "PATH": paths}, cwd=tmp, capture_output=True, timeout=45,
    )
    if result.returncode:
        info["error"] = "پروګرام جوړ نه شو. د ژبې کتابتون او Clang وګوره. Check the matching runtime, linker and system SDK."
        return
    info["native_build"] = True


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("folder", type=Path, nargs="?", default=Path.cwd())
    args.add_argument("--compiler", help="Absolute trusted executable")
    args.add_argument(
        "--show-paths",
        action="store_true",
        help="Include machine-specific paths for local use",
    )
    args.add_argument("--native", action="store_true", help="Compile a private greeting to check the runtime and linker")
    opts = args.parse_args()
    report = inspect(opts.folder.resolve(), opts.compiler, opts.native)
    if not opts.show_paths:
        for key in ("root", "compiler", "runtime", "linker"):
            report.pop(key, None)
    print(json.dumps(report, ensure_ascii=False, indent=2))
    sys.exit(0 if report["ok"] else 1)
