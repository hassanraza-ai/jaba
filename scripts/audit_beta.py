"""Replay the P1 baseline from an unmodified public beta 2 download."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import zipfile

from kit import CLI, HOST, SYSTEM

ROOT = Path(__file__).resolve().parents[1]
KIT = "jaba-0.12.0-beta.2-" + HOST
REVISION = "210029e3da1d9adea93f1e02e375c856d1be454a"
MANIFESTS = {
    "linux-x86_64": "7e923c976988afeb470208421e62d5c06ad143361ab6736240aaaf608e9d2bc3",
    "windows-x86_64": "841fa526861498e7c1369f56adb67a7168908370783ac89ffd242e42dd936a74",
    "macos-x86_64": "5d5d1d49f4747238c3cd47e004bed3c56a9b966c68cf8684a40a669f20a8acd0",
    "macos-aarch64": "6eb6f3040241057f8f5509cdfe1f2476ef4c897f8cdc390a072c129a63f6a462",
}
LINUX = ("catalog_cases", "schedules", "tasks", "channels", "locks", "interop",
         "python_bridge", "native", "differential", "sanitizers", "audit_cleanup")
DESKTOP = ("catalog_cases", "audit_cleanup", "desktop", "differential", "native")


def unpack(archive, work):
    suffix = {"linux": ".tar.gz", "windows": ".zip", "macos": ".pkg"}[SYSTEM]
    catalog = json.loads((ROOT / "scripts/beta-downloads.json").read_bytes())
    expected = catalog[KIT + suffix]
    data = archive.read_bytes()
    if len(data) != expected["bytes"] or hashlib.sha256(data).hexdigest() != expected["sha256"]:
        raise SystemExit(f"Expected the original {KIT}{suffix} (size or SHA-256 mismatch)")
    # Extract only the verified copy, without installing or running package hooks.
    source = work / (KIT + suffix)
    source.write_bytes(data)
    if SYSTEM == "macos":
        subprocess.run(["pkgutil", "--expand-full", source, work / "pkg"],
                       check=True, timeout=60)
        return work / "pkg/Payload/opt" / KIT
    if SYSTEM == "windows":
        with zipfile.ZipFile(source) as package:
            package.extractall(work)
    else:
        with tarfile.open(source, "r:gz") as package:
            package.extractall(work, filter="data")
    return work / KIT


def replay(archive, work):
    kit = unpack(archive, work)
    env = {k: v for k, v in os.environ.items()
           if not k.startswith(("JABA_", "PYTHON"))}
    env.update(PYTHONUTF8="1", PYTHONDONTWRITEBYTECODE="1")
    cli = kit / CLI
    subprocess.run([sys.executable, ROOT / "scripts/kit.py", "identity", kit,
                    "--sha256", MANIFESTS[HOST], "--revision", REVISION],
                   check=True, env=env, cwd=work, timeout=60)
    probe = json.loads(subprocess.check_output([cli, "halat", "--native", "--json"],
                                              env=env, cwd=work, timeout=60))
    if not (probe["ok"] and probe["native_build"] and probe["revision"] == REVISION):
        raise SystemExit(f"Native probe failed: {probe}")
    print(probe, flush=True)
    suites = LINUX if SYSTEM == "linux" else DESKTOP
    for suite in suites:
        print(f"Running {suite}", flush=True)
        options = ["--memory"] if suite == "native" and SYSTEM == "linux" else []
        subprocess.run([sys.executable, "-u", ROOT / "tests" / (suite + ".py"), cli, *options],
                       check=True, env=env, cwd=ROOT, timeout=900)
    print(f"P1 passed {len(suites)} suites on {KIT} at {REVISION}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="jaba-p1-") as folder:
        replay(args.archive, Path(folder))
