"""Stage a local, revision-specific Jaba development kit and check its files.

No signing, network access or deployment. A digest verifies consistency only.
Use a trusted checkout to create the manifest and retain its digest separately.
"""
import argparse
import hashlib
import json
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile

REPO = Path(__file__).resolve().parents[1]
MANIFEST = "jaba-kit.json"
BETA = "0.12.0-beta.2"
# Older, already published kits remain readable for explicit offline rollback.
SUPPORTED_BETAS = ("0.12.0-beta.1", BETA)


COMPLETE = "zig-0.14.1-x86_64-linux-gnu.2.39"


def kit_id(compiler, revision, host, toolchain=None):
    if toolchain is not None:
        if host != "linux-x86_64" or toolchain != COMPLETE:
            raise ValueError("Unsupported bundled toolchain")
        return kit_id(compiler, revision, host) + "-complete"
    if compiler in SUPPORTED_BETAS:
        return f"{compiler}-{host}"
    if compiler == "0.6.0":
        return f"0.9.0-dev.{revision[:12]}-{host}"
    raise ValueError("Unsupported kit compiler")


SYSTEM = {"linux": "linux", "darwin": "macos", "win32": "windows"}[sys.platform]
ARCH = {"amd64": "x86_64", "arm64": "aarch64"}.get(platform.machine().lower(), platform.machine().lower())
HOST = f"{SYSTEM}-{ARCH}"
CLI = "bin/jaba.exe" if SYSTEM == "windows" else "bin/jaba"
RUNTIME = "lib/jaba_runtime.lib" if SYSTEM == "windows" else "lib/libjaba_runtime.a"
REQUIRED = (CLI, RUNTIME, "guide/index.html", "share/jaba/words.txt", "share/jaba/catalog.txt",
            "scripts/editor_doctor.py", "scripts/kit.py", "notices/DEPENDENCIES.txt",
            "editors/vscode/words.json", "examples/school/src/main.jaba", "examples/roster/src/main.jaba")


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def inventory(root):
    records = {}
    for path in sorted(root.rglob("*")):
        name = path.relative_to(root).as_posix()
        if path.is_symlink():
            raise ValueError(f"ناسم تړاو — {name}")
        if path.is_dir() or name == MANIFEST:
            continue
        if not path.is_file():
            raise ValueError(f"ناسم فايل — {name}")
        records[name] = digest(path)
    return records


def verify(root, expected=None):
    path = root / MANIFEST
    if not root.is_dir() or root.is_symlink() or path.is_symlink() or not path.is_file():
        raise ValueError("د بنډل لړليک نشته")
    raw = path.read_bytes()
    if expected is not None and hashlib.sha256(raw).hexdigest() != expected:
        raise ValueError("د بنډل لړليک بدل شوے دے")
    data = json.loads(raw.decode("utf-8"))
    rev = data["revision"]
    if (data["schema"] != 1 or data["host"] != HOST or not re.fullmatch("[a-f0-9]{40}", rev)
            or data["id"] != kit_id(data["compiler"], rev, HOST, data.get("toolchain"))
            or data["server"] != data["compiler"]
            or data["protocol"] != "LSP"):
        raise ValueError("د بنډل نسخه يا نظام سم نه دے")
    records = inventory(root)
    if data.get("toolchain") == COMPLETE:
        if not (root / "toolchain/zig").is_file() or not (root / "toolchain/lib/std/std.zig").is_file():
            raise ValueError("Missing Complete toolchain")
    elif (root / "toolchain").exists():
        raise ValueError("Unexpected toolchain in Lite kit")
    if data["compiler"] == BETA:
        for name in ("LICENSE", "LICENSING.md"):
            if name not in records:
                raise ValueError("Missing Jaba licensing file: " + name)
    for name in REQUIRED:
        if name not in records:
            raise ValueError(f"فايل نشته — {name}")
    for name in sorted(set(records) | set(data["files"])):
        if records.get(name) != data["files"].get(name):
            raise ValueError(f"فايل بدل شوے دے — {name}")
    return data


def stage(root, build, notices, revision):
    if not re.fullmatch("[a-f0-9]{40}", revision):
        raise ValueError("Use a full source revision")
    if root.exists() or root.is_symlink():
        raise ValueError("Choose a new destination")
    root.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=root.parent) as tmp:
        out = Path(tmp) / "kit"
        out.mkdir()

        def copy(src, name):
            dest = out / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dest)
            dest.chmod(0o755 if name == CLI else 0o644)

        copy(build / Path(CLI).name, CLI)
        copy(build / Path(RUNTIME).name, RUNTIME)
        for name in ("words.txt", "glosses.txt", "examples.txt"):
            copy(REPO / "crates/input/src" / name, "share/jaba/"+name)
        for name in ("LICENSE", "LICENSING.md", "Cargo.lock", "scripts/editor_doctor.py", "scripts/kit.py", "scripts/kit_manager.py", "scripts/jaba_manager.py", "scripts/desktop_actions.py",
                     "examples/salam.jaba", "examples/score.jaba", "examples/school/jaba.toml",
                     "examples/school/src/main.jaba", "examples/school/src/حساب.jaba",
                     "examples/school/tests/score.jaba", "examples/school/tests/score.stdout",
                     "examples/handoff/jaba.toml", "examples/handoff/src/main.jaba",
                     "examples/handoff/src/راپور.jaba", "examples/handoff/tests/student.jaba",
                     "examples/handoff/tests/student.stdout",
                     "examples/roster/jaba.toml", "examples/roster/src/main.jaba",
                     "examples/roster/README.md", "examples/roster/commands.txt",
                     "examples/roster/session.txt", "examples/roster/expected.txt",
                     "editors/vscode/words.json", "editors/vscode/snippets.json"):
            copy(REPO/name, name)
        for src, dest in [(REPO/"dist/site", "guide"), (notices, "notices")]:
            inventory(src)  # refuse symlinks and special files
            shutil.copytree(src, out/dest)
        cli = (out / CLI).resolve()
        catalog = subprocess.check_output([cli, "kitabtoon"], cwd=tmp, timeout=15)
        (out / "share/jaba/catalog.txt").write_bytes(catalog)
        result = subprocess.check_output([sys.executable, out.resolve() / "scripts/editor_doctor.py",
                                          "--compiler", cli, "--native"], cwd=tmp, timeout=65)
        info = json.loads(result)
        editor = json.loads((REPO/"editors/vscode/package.json").read_text(encoding="utf-8"))
        compiler = info["version"].split()[-1]
        if compiler in SUPPORTED_BETAS and compiler != BETA:
            raise ValueError("Use the matching checkout to stage an older beta")
        if compiler == BETA:
            for name in ("README.md", "day.txt", "expected.txt", "jaba.toml", "src/main.jaba"):
                copy(REPO/"examples/shop"/name, "examples/shop/"+name)
            copy(REPO/"BETA.md", "BETA.md")
            copy(REPO/"crates/codegen/src/runtime.h", "include/runtime.h")
            copy(REPO/"crates/codegen/src/abi.h", "include/abi.h")
            for src in sorted((REPO/"examples").glob("*.jaba")):
                copy(src, "examples/"+src.name)
        data = dict(schema=1, id=kit_id(compiler, revision, HOST), revision=revision, host=HOST,
                    compiler=compiler, server=info["server_version"],
                    protocol=info["protocol"], capabilities=info["capabilities"],
                    editor_assets=editor["version"], files=inventory(out))
        (out/MANIFEST).write_text(json.dumps(data, ensure_ascii=False, sort_keys=True, indent=2)+"\n",
                                  encoding="utf-8")
        verify(out)
        if SYSTEM != "windows":
            out.chmod(0o755)
            for item in out.rglob("*"):
                item.chmod(0o755 if item.is_dir() or item == out/CLI else 0o644)
        out.rename(root)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    commands = parser.add_subparsers(dest="command", required=True)
    create = commands.add_parser("stage")
    create.add_argument("destination", type=Path)
    create.add_argument("--build", type=Path, required=True)
    create.add_argument("--notices", type=Path, required=True)
    create.add_argument("--revision", required=True)
    check = commands.add_parser("verify")
    check.add_argument("destination", type=Path)
    check.add_argument("--sha256")
    identity = commands.add_parser("identity", help="د بنډل پېژندنه")
    identity.add_argument("destination", type=Path)
    identity.add_argument("--sha256", required=True)
    identity.add_argument("--revision", required=True)
    args = parser.parse_args()
    try:
        if args.command == "stage":
            stage(args.destination, args.build, args.notices, args.revision)
        data = verify(args.destination, getattr(args, "sha256", None))
        if args.command == "identity":
            if args.revision != data["revision"]:
                raise ValueError("د بنډل او د سرچينې نسخې يو شان نه دي")
            # Report only verified identifiers. Never invoke an installed program.
            print(json.dumps(dict(schema=1, kit=data["id"], revision=data["revision"],
                                  host=data["host"], compiler=data["compiler"], server=data["server"],
                                  manifest_sha256=args.sha256, compiler_sha256=data["files"][CLI],
                                  runtime_sha256=data["files"][RUNTIME]), sort_keys=True))
        else:
            print(data["id"], digest(args.destination/MANIFEST), len(data["files"]), "files")
    except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError) as exc:
        sys.exit(f"غلطي — {exc}")
