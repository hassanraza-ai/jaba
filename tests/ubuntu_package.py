"""Install and remove both Ubuntu candidates in temporary directories."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import kit
from ubuntu_package import package
from first_session import exercise as first_session


def run(*args, **opts):
    return subprocess.run(args, check=True, timeout=120, **opts)


def exercise(root, home, expected, commands):
    kit.verify(root, expected)
    env = {"HOME": str(home), "PATH": f"{commands}:/usr/bin:/bin", "LANG": "C.UTF-8"}
    path = shutil.which("jaba", path=env["PATH"])
    assert path and Path(path).samefile(root / kit.CLI)
    run("jaba", "--version", env=env, cwd=home)
    run("jaba", "naway", "salam", env=env, cwd=home)
    project = home / "salam"
    run("jaba", "wagora", env=env, cwd=project)
    greeting = run("jaba", "wachalawa", env=env, cwd=project, stdout=subprocess.PIPE)
    assert "سلام" in greeting.stdout.decode(), greeting.stdout
    run(sys.executable, root / "scripts/editor_doctor.py", "--native", cwd=home, env=env)
    exe = home / "hello"
    run("jaba", "jor", "kra", root / "examples/salam.jaba", "-o", exe, cwd=home, env=env)
    result = run(exe, cwd=home, env=env, stdout=subprocess.PIPE)
    assert result.stdout.decode().strip() == "سلام دنيا", result.stdout
    exe.unlink()
    kit.verify(root, expected)


def test(source, work):
    expected = kit.digest(source / kit.MANIFEST)
    info = kit.verify(source, expected)
    name = "jaba-" + info["id"]
    out = work / "candidates"
    try:
        package(source, "0" * 64, out)
    except ValueError:
        assert not out.exists()
    else:
        raise AssertionError("Accepted a bad manifest digest")
    package(source, expected, out)
    run("sha256sum", "--check", "SHA256SUMS", cwd=out)
    archive, = out.glob("*.tar.gz")
    deb, = out.glob("*.deb")
    run("tar", "-xzf", archive, "-C", work)
    with tempfile.TemporaryDirectory(dir=work) as home:
        exercise(work / name, Path(home), expected, work / name / "bin")
    run(sys.executable, "tests/templates.py", work / name / kit.CLI)
    first_session(work / name, "tar.gz")
    shutil.rmtree(work / name)
    assert not (work / name).exists()

    # Use a private dpkg root. Copy the installed package inventory for
    # dependency resolution. No maintainer scripts or host filesystem changes.
    root = work / "system"
    db = root / "var/lib/dpkg"
    db.mkdir(parents=True)
    shutil.copyfile("/var/lib/dpkg/status", db / "status")
    (db / "info").mkdir()
    for listing in Path("/var/lib/dpkg/info").glob("*.list"):
        shutil.copyfile(listing, db / "info" / listing.name)
    package_name = "jaba-beta-kit" if info["compiler"] == kit.BETA else "jaba-dev-kit"
    if f"Package: {package_name}\n".encode() in (db / "status").read_bytes():
        raise RuntimeError(f"Use a clean host without {package_name}")
    dpkg = ["dpkg", f"--root={root}", "--force-not-root", "--no-triggers"]
    run(*dpkg, "--install", deb)
    installed = root / "opt" / name
    mime = root / "usr/share/mime/packages/io.github.hassanraza_ai.Jaba.xml"
    assert mime.is_file()
    if shutil.which("update-mime-database"):
        env = dict(os.environ, XDG_DATA_HOME=str(work / "data"), HOME=str(work))
        database = work / "data/mime"
        (database / "packages").mkdir(parents=True)
        shutil.copyfile(mime, database / "packages" / mime.name)
        run("update-mime-database", database, env=env)
        assert "text/x-jaba:*.jaba" in (database / "globs2").read_text()
        assert "text/x-jaba text/plain" in (database / "subclasses").read_text()
        if shutil.which("gio"):
            source_file = work / "زما (1) ; تمرين.jaba"
            source_file.write_text('وليکه("سلام")', encoding="utf-8")
            result = run("gio", "info", "-a", "standard::content-type", source_file,
                         env=env, stdout=subprocess.PIPE)
            assert b"text/x-jaba" in result.stdout, result.stdout
        print("Verified source MIME registration")
    with tempfile.TemporaryDirectory(dir=work) as home:
        command = root / "usr/bin/jaba"
        assert command.is_symlink() and command.samefile(installed / kit.CLI)
        exercise(installed, Path(home), expected, command.parent)
    first_session(installed, "deb")
    run(*dpkg, "--purge", package_name)
    assert not installed.exists() and not os.path.lexists(command) and not mime.exists()
    assert (source / kit.MANIFEST).is_file()
    print("Verified archive and isolated dpkg install, native greeting and removal", info["id"])

    # Export the very same installers only after install, use and removal passed.
    if "JABA_BETA_OUTPUT" in os.environ:
        assert info["compiler"] == kit.BETA and info["revision"] == os.environ["GITHUB_SHA"]
        shutil.copytree(out, Path(os.environ["JABA_BETA_OUTPUT"]))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="Jaba ازموينه ") as folder:
        work = Path(folder)
        if len(sys.argv) == 2:
            source = Path(sys.argv[1]).resolve(strict=True)
        else:
            build = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "release"
            revision = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
            source = work / "kit"
            run(sys.executable, "scripts/notices.py", work / "notices")
            kit.stage(source, build, work / "notices", revision)
            run(sys.executable, "tests/kit.py", source)
            run(sys.executable, "tests/install_health.py", source)
        test(source, work)
