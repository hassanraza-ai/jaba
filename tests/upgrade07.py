"""Replay the pinned v0.6 Linux archive with an independent development compiler.

Run offline with Python 3.12 and Clang 18. Use separate project, compiler and
cache roots so the second run cannot silently use the first executable.
"""
from hashlib import file_digest
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

current = Path(sys.argv[1]).resolve(strict=True)
archive = Path(sys.argv[2]).resolve(strict=True)
expected = "42c1eec9a93121457f4acc26d74852e532e88f211add136bfdd906fa91805b69"
with archive.open("rb") as stream:
    if file_digest(stream, "sha256").hexdigest() != expected:
        sys.exit("Expected the original v0.6.0 Linux archive. See plan/v0.6.md.")


def run(cli, folder, *args, data=b""):
    home = folder.parent / "home"
    home.mkdir(exist_ok=True)
    result = subprocess.run(
        [cli, *args], cwd=folder, input=data, timeout=60, capture_output=True,
        env={"HOME": str(home), "PATH": "/usr/bin:/bin", "LANG": "C.UTF-8"},
    )
    assert result.returncode == 0, (cli, args, result.stderr.decode())
    return result.stdout


def snapshot(root):
    return {p.relative_to(root): p.read_bytes() for p in root.rglob("*")
            if p.is_file() and p.suffix in {".jaba", ".toml", ".lock", ".stdout"}}


with tempfile.TemporaryDirectory(prefix="ژبه 07 ") as tmp:
    base = Path(tmp)
    with tarfile.open(archive) as package:
        package.extractall(base, filter="data")
    release = base / "jaba-0.6.0-linux-x86_64"
    old = release / "bin/jaba"
    assert (release / "BUILD.txt").read_text().splitlines()[1] == "29a9001732d38fdeed04e7c969c3702e0980b953"
    assert old.read_bytes() != current.read_bytes()
    examples = release / "examples"
    programs = sorted(examples.glob("*.jaba"))
    assert len(programs) == 16
    outputs = {}
    for label, cli in [("released", old), ("development", current)]:
        root = base / label
        folder = root / "بېلګې"
        folder.mkdir(parents=True)
        (folder / "register.txt").write_text("مريم\nحسن\n")
        (folder / "scores.csv").write_text("مريم,۰\nحسن,۸۰\nناسم\n")
        for src in programs:
            shutil.copyfile(src, folder / src.name)
            for flags in ([], ["--release"]):
                output = run(cli, folder, "wachalawa", src.name, *flags, data="سلام\n".encode())
                assert output and outputs.setdefault(src.name, output) == output, (src, flags, output)
                assert (folder / src.name).read_bytes() == src.read_bytes()
        print(label, len(programs) * 2, "standalone executions passed", flush=True)

    # Create an old lock, then open a fresh copy in the new toolchain.
    original = base / "released/ښوونځے"
    shutil.copytree(examples / "school", original)
    run(old, original, "taza_ka", "--offline")
    saved = snapshot(original)
    assert Path("jaba.lock") in saved
    school = base / "development/ښوونځے"
    shutil.copytree(original, school)
    flags = ["--locked", "--offline"]
    wanted = (school / "tests/score.stdout").read_bytes()
    for cli, path in [(old, original), (current, school)]:
        run(cli, path, "wagora", *flags)
        run(cli, path, "wazmoya", *flags)
        assert run(cli, path, "wachalawa", *flags) == wanted
        assert snapshot(path) == saved
    assert b"compiler " in run(current, school, "badlawal")
    assert snapshot(school) == saved
    run(current, school, "badlawal", "--apply", "compiler")
    changed = {k for k,v in snapshot(school).items() if saved.get(k) != v}
    assert changed == {Path("jaba.toml"), Path("jaba.lock")}, changed
    run(current, school, "wazmoya", *flags)
    assert run(current, school, "wachalawa", *flags, "--release") == wanted
    assert not run(current, school, "badlawal")
    assert run(old, original, "wachalawa", *flags) == wanted
    assert snapshot(original) == saved
    print("Locked school replay, preview, selective migration and untouched original passed")
