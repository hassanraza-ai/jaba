"""Test source-only installation without importing a provider or requesting devices."""

from hashlib import sha256
from pathlib import Path
import subprocess as sp
import sys
import tempfile
from zipfile import ZipFile

root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root / "scripts"))
from provider_kit import EXTRAS, install, members, pack

cli = Path(sys.argv[1]).resolve(strict=True)


def fails(action, *args):
    try:
        action(*args)
    except (OSError, ValueError):
        return
    raise AssertionError("Accepted an invalid installation")


def exercise(base, name):
    first = base / "first.zip"
    second = base / "second.zip"
    output = base / "جلا پروګرام"
    digest = pack(name, first)
    assert pack(name, second) == digest and first.read_bytes() == second.read_bytes()
    fails(pack, name, first)
    fails(install, name, first, output, "0" * 64)
    other = next(item for item in EXTRAS if item != name)
    fails(install, other, first, output, digest)
    with ZipFile(second, "a") as archive:
        archive.writestr("../outside", b"unexpected")
    fails(install, name, second, output, sha256(second.read_bytes()).hexdigest())
    assert not output.exists() and not (base / "outside").exists()
    with second.open("wb") as f:
        f.write(first.read_bytes()[:100])
    fails(install, name, second, output, digest)
    project = install(name, first, output, digest)
    assert sorted(p.relative_to(output).as_posix() for p in output.rglob("*") if p.is_file()) == members(name)
    for path in members(name):
        if not path.endswith("README.md"):
            assert (output / path).read_bytes() == (root / path).read_bytes()
    personal = project / "personal.txt"
    personal.write_text("مه يې بدلوه")
    fails(install, name, first, output, digest)
    assert personal.read_text() == "مه يې بدلوه"
    sp.run([cli, "wagora", "--offline"], cwd=project, timeout=30, check=True)
    sp.run([cli, "jor", "kra", "--offline", "-o", "demo"], cwd=project, timeout=60, check=True)
    print(name, "independent source install and native build passed", flush=True)


with tempfile.TemporaryDirectory(prefix="بنډل ") as directory:
    base = Path(directory)
    src = base / "base.jaba"
    src.write_text('وليکه("سلام")\n')
    for name in [*EXTRAS, None]:
        assert sp.check_output([cli, "wachalawa", src], cwd=base, timeout=50) == "سلام\n".encode()
        if name:
            with tempfile.TemporaryDirectory(dir=base) as temp:
                exercise(Path(temp), name)
print("Base greeting passed before, between and after the three installations")
