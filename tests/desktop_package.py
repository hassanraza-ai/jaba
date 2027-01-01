"""Exercise freshly built installers only on disposable GitHub-hosted runners."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import kit
from desktop_package import package, receipt
from first_session import exercise as first_session


def run(*args, **kwargs):
    return subprocess.run(args, check=True, timeout=240, **kwargs)


def smoke(root, home, expected):
    kit.verify(root, expected)
    env = dict(os.environ, PATH=str(root / "bin") + os.pathsep + os.environ["PATH"])
    selected = shutil.which(Path(kit.CLI).name, path=env["PATH"])
    assert selected and (root / kit.CLI).samefile(selected), (selected, root)
    run(sys.executable, root / "scripts/editor_doctor.py", "--compiler", root / kit.CLI,
        "--native", env=env, cwd=home)
    exe = home / ("hello.exe" if os.name == "nt" else "hello")
    run(root / kit.CLI, "jor", "kra", root / "examples/salam.jaba", "-o", exe,
        cwd=home, env=env)
    result = run(exe, cwd=home, env=env, stdout=subprocess.PIPE)
    assert result.stdout.decode().strip() == "سلام دنيا", result.stdout
    exe.unlink()
    kit.verify(root, expected)


def registered(root, home, path, started, clean=False):
    env = dict(os.environ, PATH=path)
    if clean:
        # Keep OS conventions but remove the build job's SDK and compiler hints.
        env = {k: v for k, v in env.items() if k.upper() in {
            "PATH", "PATHEXT", "SYSTEMROOT", "SYSTEMDRIVE", "WINDIR", "USERPROFILE",
            "TEMP", "TMP", "COMSPEC", "PROGRAMFILES", "PROGRAMFILES(X86)", "PROGRAMW6432",
            "LOCALAPPDATA", "APPDATA", "PROGRAMDATA", "PROCESSOR_ARCHITECTURE"}}
    selected = shutil.which(Path(kit.CLI).name, path=path)
    assert selected and (root / kit.CLI).samefile(selected), selected
    run("jaba", "--version", cwd=home, env=env)
    run("jaba", "naway", "salam", cwd=home, env=env)
    run("jaba", "wagora", cwd=home / "salam", env=env)
    run("jaba", "jor", "kra", "-o", "greeting", cwd=home / "salam", env=env)
    output = home / "salam" / ("greeting.exe" if os.name == "nt" else "greeting")
    assert run(output, cwd=home, env=env, stdout=subprocess.PIPE).stdout.decode().strip() == "سلام دنيا"
    reply = run("jaba", "wachalawa", cwd=home / "salam", env=env, stdout=subprocess.PIPE)
    assert "سلام" in reply.stdout.decode(), reply.stdout
    elapsed = time.monotonic() - started
    print(f"Prepared {kit.HOST} {root} install through build and greeting {elapsed:.2f}s", flush=True)
    assert elapsed < 300
    if os.environ.get("JABA_INSTALL_GUI") == "1":
        run(sys.executable, "tests/gui_install.py", root, env=env)


def registry_path(system=False):
    import winreg
    root = winreg.HKEY_LOCAL_MACHINE if system else winreg.HKEY_CURRENT_USER
    where = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment" if system else "Environment"
    with winreg.OpenKey(root, where) as key:
        try:
            return winreg.QueryValueEx(key, "Path")
        except FileNotFoundError:
            return "", None


def test(work):
    source = work / "kit"
    out = work / "packages"
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    run(sys.executable, "scripts/notices.py", work / "notices")
    kit.stage(source, Path("target/release"), work / "notices", revision)
    expected = kit.digest(source / kit.MANIFEST)
    info = kit.verify(source, expected)
    print("Kit", info["id"], expected, "editor", info["editor_assets"], flush=True)
    run(sys.executable, "tests/kit.py", source)
    run(sys.executable, "tests/install_health.py", source)
    run(sys.executable, "tests/editor_setup.py", source / kit.CLI)
    package(source, expected, out)
    name = "jaba-" + info["id"]
    for line in (out / "SHA256SUMS").read_text().splitlines():
        checksum, filename = line.split("  ")
        assert kit.digest(out / filename) == checksum
    if kit.SYSTEM == "windows":
        with zipfile.ZipFile(out / f"{name}.zip") as archive:
            archive.extractall(work)
        with tempfile.TemporaryDirectory(dir=work) as home:
            smoke(work / name, Path(home), expected)
        first_session(work / name, "zip")
        shutil.rmtree(work / name)
        app = work / "Jaba نصب"
        before = registry_path()
        flags = ["/CURRENTUSER", "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]
        installer = out / f"{name}-setup.exe"
        if os.environ.get("JABA_INSTALL_GUI") == "1":
            from windows_cancel import cancel
            cancel(installer, work / "لغوه")
            assert registry_path() == before
        occupied = work / "زما فولډر"
        sentinel = occupied / "kit/personal"
        sentinel.parent.mkdir(parents=True)
        sentinel.write_bytes(b"private")
        rejected = subprocess.run([installer, *flags, f"/DIR={occupied}"], timeout=90)
        assert rejected.returncode != 0 and sentinel.read_bytes() == b"private"
        assert not (occupied / "kit" / kit.CLI).exists() and registry_path() == before
        started = time.monotonic()
        run(installer, *flags, f"/DIR={app}")
        with tempfile.TemporaryDirectory(dir=work) as home:
            current, kind = registry_path()
            assert current.split(";").count(str(app / "kit/bin")) == 1
            assert before[1] is None or before[1] == kind
            # On Windows CreateProcess resolves the executable on the
            # parent's PATH before applying the environment passed to it.
            original = os.environ["PATH"]
            os.environ["PATH"] = original + ";" + os.path.expandvars(current)
            try:
                registered(app / "kit", Path(home), os.environ["PATH"], started)
            finally:
                os.environ["PATH"] = original
            smoke(app / "kit", Path(home), expected)
        first_session(app / "kit", "setup")
        # Simulate a missing file and a PATH edit made after setup.
        import winreg
        guide = app / "kit/guide/index.html"
        guide.unlink()
        run(installer, *flags, f"/DIR={app}")
        assert registry_path() == (current, kind)
        kit.verify(app / "kit", expected)
        extra = str(work / "personal tools")
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, "Environment", 0, winreg.KEY_SET_VALUE) as key:
            winreg.SetValueEx(key, "Path", 0, kind, current + ";" + extra)
        run(app / "unins000.exe", *flags)
        for _ in range(100):
            if not app.exists():
                break
            time.sleep(0.1)
        assert not app.exists()
        assert registry_path() == ((before[0] + ";" if before[0] else "") + extra, kind)
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, "Environment", 0, winreg.KEY_SET_VALUE) as key:
            if before[1] is None:
                winreg.DeleteValue(key, "Path")
            else:
                winreg.SetValueEx(key, "Path", 0, before[1], before[0])
        assert registry_path() == before
        # Also exercise the all-users choice with no developer prompt.
        system = Path(os.environ["ProgramW6432"]) / name
        if os.path.lexists(system):
            raise RuntimeError("Expected an unused installation path")
        baseline = registry_path(True)
        admin = ["/ALLUSERS", *flags[1:]]
        started = time.monotonic()
        run(out / f"{name}-setup.exe", *admin, f"/DIR={system}")
        try:
            path, kind = registry_path(True)
            assert path.split(";").count(str(system / "kit/bin")) == 1
            assert baseline[1] == kind and registry_path() == before
            search = os.path.expandvars(path + ";" + before[0])
            # Resolve Jaba in a fresh process. Do not
            # inherit a toolchain search path from the running job.
            original = os.environ["PATH"]
            os.environ["PATH"] = search
            try:
                with tempfile.TemporaryDirectory(dir=work) as home:
                    registered(system / "kit", Path(home), search, started, clean=True)
            finally:
                os.environ["PATH"] = original
        finally:
            run(system / "unins000.exe", *admin)
        for _ in range(100):
            if not system.exists():
                break
            time.sleep(0.1)
        assert not system.exists() and registry_path(True) == baseline
    else:
        dest = Path("/opt") / name
        if dest.exists() or dest.is_symlink() or subprocess.call(["pkgutil", "--pkg-info", receipt(info)]) == 0:
            raise RuntimeError("Expected a clean runner")
        registration = Path("/etc/paths.d") / name
        assert not os.path.lexists(registration)
        package_cmd = ["sudo", "installer", "-pkg", out / f"{name}.pkg", "-target", "/"]
        # A different owner's entry must prevent the entire transaction.
        existing = work / "personal"
        existing.write_text("/opt/existing/bin\n")
        run("sudo", "cp", "-n", existing, registration)
        try:
            assert subprocess.run(package_cmd, timeout=90).returncode != 0
            assert registration.read_bytes() == existing.read_bytes() and not dest.exists()
        finally:
            if registration.exists() and registration.read_bytes() == existing.read_bytes():
                run("sudo", "rm", registration)
        started = time.monotonic()
        run(*package_cmd)
        run("pkgutil", "--pkg-info", receipt(info))
        assert registration.read_text().strip() == str(dest / "bin")
        path = run("/bin/zsh", "-lc", 'print -r -- "$PATH"', stdout=subprocess.PIPE,
                   env={"HOME": str(work), "PATH": "/usr/bin:/bin"}).stdout.decode().strip()
        registered(dest, work, path, started)
        smoke(dest, work, expected)
        first_session(dest, kit.HOST + ".pkg")
        # Only remove this revision's newly verified payload on the runner.
        run("sudo", "rm", str(registration))
        run("sudo", "rm", "-r", str(dest))
        run("sudo", "pkgutil", "--forget", receipt(info))
        assert not dest.exists() and not registration.exists()
    print("Verified desktop installation, native greeting and removal", info["id"])

    # Export the very same installers only after install, use and removal passed.
    if "JABA_BETA_OUTPUT" in os.environ:
        assert info["compiler"] == kit.BETA and info["revision"] == os.environ["GITHUB_SHA"]
        shutil.copytree(out, Path(os.environ["JABA_BETA_OUTPUT"]))


if __name__ == "__main__":
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted" or os.environ.get("GITHUB_ACTIONS") != "true":
        sys.exit("Use a disposable GitHub-hosted runner")
    if kit.HOST != sys.argv[1]:
        sys.exit(f"Expected {sys.argv[1]}, found {kit.HOST}")
    with tempfile.TemporaryDirectory(prefix="Jaba ژبه ") as tmp:
        test(Path(tmp).resolve())
