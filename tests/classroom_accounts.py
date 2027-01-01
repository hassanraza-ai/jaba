"""Ubuntu only. Run in a disposable, networkless container with two trusted kits.

Mount the kits and this script read-only. See plan/install/09-offline.md.
Only the test harness needs permission to switch accounts.
"""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile


def rehearsal(first, second):
    if os.getuid() != 0 or not Path("/.dockerenv").exists() or not __debug__:
        sys.exit("Use a disposable Docker container with assertions enabled")
    assert {name for _, name in socket.if_nameindex()} == {"lo"}
    assert all(os.statvfs(p).f_flag & os.ST_RDONLY for p in (first, second))
    with tempfile.TemporaryDirectory(dir="/tmp") as folder:
        root = Path(folder)
        root.chmod(0o711)
        for uid in (1000, 1001):
            home = root / str(uid)
            home.mkdir(mode=0o700)
            os.chown(home, uid, uid)
        for phase in ("start", "exercise", "remove"):
            for uid in (1000, 1001):
                home = root / str(uid)
                env = dict(PATH="/usr/bin:/bin", LANG="C.UTF-8", HOME=str(home), TMPDIR=str(home),
                           XDG_CACHE_HOME=str(home / ".cache"))
                subprocess.run([sys.executable, "-I", Path(__file__).resolve(), first, second, phase],
                               user=uid, group=uid, extra_groups=[], umask=0o077,
                               cwd=home, env=env, check=True, timeout=180)


def student(first, second, phase):
    uid = os.getuid()
    home = Path.home()
    assert uid in (1000, 1001) and home.name == str(uid) and not os.getgroups()
    other = home.parent / str(2001 - uid)
    source = Path("زما درس/src/main.jaba")
    lesson = Path("زما تمرين.jaba")
    cache = Path(os.environ["XDG_CACHE_HOME"]) / "student"
    store = Path(".jaba-kits")
    record = store / "state.json"
    manager = [sys.executable, first / "scripts/kit_manager.py"]

    def run(*args, cwd=home):
        return subprocess.check_output(args, cwd=cwd, timeout=60, text=True).strip()

    def package(path):
        # Fixture integrity only. The caller independently verifies both inputs.
        manifest = (path / "jaba-kit.json").read_bytes()
        return json.loads(manifest)["id"], [path, "--sha256", hashlib.sha256(manifest).hexdigest()]

    current, install = package(first)
    alternate, update = package(second)
    assert current != alternate
    if phase == "start":
        cache.parent.mkdir()
        cache.write_text(str(uid))
        run(first / "bin/jaba", "naway", "salam")
        Path("salam").rename(source.parents[1])
        with source.open("a") as stream:
            stream.write(f"\n# {uid}\n")
        run(*manager, "install", *install)
        lesson.write_bytes(source.read_bytes())
        Path("selection").write_bytes(record.read_bytes())
        return

    assert source.read_bytes() == lesson.read_bytes()
    assert cache.read_text() == str(uid)
    assert json.loads(record.read_bytes())["current"] == current
    if phase == "exercise":
        assert record.read_bytes() == Path("selection").read_bytes()
        for path in (source, lesson, record, cache.relative_to(home)):
            for mode in ("rb", "r+b"):
                try:
                    with (other / path).open(mode):
                        raise AssertionError("Private file accessible from another account")
                except PermissionError:
                    pass
        saved = record.read_bytes()
        record.write_text(json.dumps(dict(json.loads(saved), current=alternate)))
        stale = subprocess.run([*manager, "current"], capture_output=True, timeout=20)
        assert stale.returncode != 0 and b"Unknown kit in selection" in stale.stderr
        record.write_bytes(saved)
        with (store / ".lock").open("a+b") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            result = subprocess.run([*manager, "update", *update], capture_output=True, timeout=20)
            assert result.returncode != 0 and b"Errno 11" in result.stderr, result
        assert not (store / alternate).exists() and record.read_bytes() == Path("selection").read_bytes()
        run(*manager, "update", *update)
        assert json.loads(record.read_bytes())["current"] == alternate
        assert run(*manager, "run", "--", "wachalawa", cwd=source.parents[1]) == "سلام دنيا"
        run(*manager, "rollback")
        run(*manager, "uninstall", alternate)
    else:
        assert phase == "remove"
        assert run(*manager, "run", "--", "wachalawa", cwd=source.parents[1]) == "سلام دنيا"
        assert run(*manager, "run", "--", "wachalawa", lesson) == "سلام دنيا"
        run(*manager, "uninstall", current)
        assert not json.loads(record.read_bytes())["kits"]
        assert not (store / current).exists() and not (store / alternate).exists()
    assert source.read_bytes() == lesson.read_bytes()
    print(uid, phase, "passed", flush=True)


if __name__ == "__main__":
    kits = [Path(arg).resolve(strict=True) for arg in sys.argv[1:3]]
    if len(sys.argv) == 3:
        rehearsal(*kits)
    else:
        student(*kits, sys.argv[3])
