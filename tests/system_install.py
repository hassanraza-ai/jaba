"""Exercise the real apt transaction on a fresh, disposable GitHub runner."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import kit
from ubuntu_package import package


def run(*args, **options):
    return subprocess.run(args, check=True, timeout=180, **options)


def test():
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted" or os.environ.get("GITHUB_ACTIONS") != "true":
        sys.exit("Use a disposable GitHub-hosted runner")
    source = Path("dist/kit")
    digest = kit.digest(source / kit.MANIFEST)
    info = kit.verify(source, digest)
    assert info["revision"] == os.environ["GITHUB_SHA"] and info["compiler"] == "0.6.0"
    command = Path("/usr/bin/jaba")
    target = Path("/opt") / ("jaba-" + info["id"])
    mime = Path("/usr/share/mime/packages/io.github.hassanraza_ai.Jaba.xml")
    if any(os.path.lexists(path) for path in (command, target, mime)) or shutil.which("jaba"):
        sys.exit("Runner already has Jaba files")
    db = Path("/var/lib/dpkg/status").read_bytes()
    if any(f"Package: {p}\n".encode() in db for p in ["jaba-beta-kit", "jaba-dev-kit"]):
        sys.exit("Need a clean package database")
    out = Path("dist/system-test")
    package(source, digest, out)
    deb, = out.glob("*.deb")
    run("sha256sum", "-c", "SHA256SUMS", cwd=out)
    with tempfile.TemporaryDirectory(prefix="زما کمپيوټر ") as tmp:
        env = {"HOME": tmp, "PATH": "/usr/local/bin:/usr/bin:/bin", "LANG": "C.UTF-8"}
        project = Path(tmp) / "salam"
        started = time.monotonic()
        # APT 2.8 skips local file acquisition with --no-download. Block
        # networking at the process boundary and keep the normal apt flow.
        run("sudo", "unshare", "--net", "--", "apt-get", "-y", "--no-remove", "install", str(deb.resolve()))
        try:
            assert command.samefile(target / kit.CLI)
            kit.verify(target, digest)
            result = run("jaba", "halat", "--native", "--json", cwd=tmp, env=env, stdout=subprocess.PIPE)
            health = json.loads(result.stdout)
            assert health["native_build"] and health["path"] == "current"
            assert health["revision"] == info["revision"]
            run("jaba", "naway", "salam", cwd=tmp, env=env)
            run("jaba", "wagora", "--offline", cwd=project, env=env)
            first = run("jaba", "wachalawa", cwd=project, env=env, stdout=subprocess.PIPE)
            assert first.stdout.decode().strip() == "سلام دنيا"
            elapsed = time.monotonic() - started
            print(f"Prepared Ubuntu apt install to greeting {elapsed:.2f}s", flush=True)
            assert elapsed < 300
            before = (project / "src/main.jaba").read_bytes()
            run("xvfb-run", "-a", "/usr/bin/python3", "tests/gui_install.py", target)
            run(sys.executable, target / "scripts/editor_doctor.py", cwd=project, env=env)
        finally:
            run("sudo", "dpkg", "--purge", "jaba-dev-kit")
        assert all(not os.path.lexists(p) for p in (command, target, mime))
        assert (project / "src/main.jaba").read_bytes() == before
        print("System registration, LSP, clean PATH, first run, purge and project retention passed")


if __name__ == "__main__":
    test()
