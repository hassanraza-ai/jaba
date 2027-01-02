"""Private lifecycle, reproducible selection and disconnected recovery with real Jaba programs."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib

cli = Path(sys.argv[1]).resolve()
examples = Path(__file__).resolve().parents[1] / "examples/package-client"
info = """authors = ["Jaba contributors"]
source = "examples/package-client"
license = "Apache-2.0"
targets = ["any"]
"""


def run(where, *args, error=None, **overrides):
    result = subprocess.run([cli, *args], cwd=where, env=dict(env, **overrides),
                            capture_output=True, text=True, timeout=60)
    assert result.returncode == (2 if error else 0), (where, args, result)
    if error:
        assert error in result.stderr and "غلطي" in result.stderr, result
        return result.stderr
    return result.stdout


def index():
    return json.loads(catalog.read_bytes())


def app(name, deps=""):
    run(root, "naway", name)
    path = root / name
    if deps:
        manifest = path / "jaba.toml"
        manifest.write_text(manifest.read_text().split("[dependencies]")[0]
                            + "[dependencies]\n" + deps + "\n")
    return path


def build(project, output):
    run(project, "jor", "kra", "--locked", "--offline", "-o", output)
    return subprocess.check_output([project / output], cwd=project, timeout=5, text=True)


def pinned(path):
    return tomllib.loads((path / "jaba.lock").read_text())["packages"]["marks"]


with tempfile.TemporaryDirectory(prefix="د بنډل ") as tmp:
    root = Path(tmp)
    reg = root / "registry"
    reg.mkdir()
    cache = root / "cache"
    env = dict(os.environ, JABA_REGISTRY=str(reg), JABA_CACHE=str(cache), JABA_OPERATOR="keeper")
    env.pop("JABA_TOKEN", None)
    demo = root / "demo"
    shutil.copytree(examples, demo)
    old, new, summary, reader = (demo / p for p in ("original", "current", "summary", "client"))
    catalog = reg / "marks/index.json"
    for path in (old, new, summary):
        (path / "jaba-package.toml").write_text(info)
    # Publication and inspection must never import or invoke project scripts.
    hook = 'from pathlib import Path\nPath("RAN").touch()\n'
    for filename in ("sitecustomize.py", "build.py", "setup.py"):
        (old / filename).write_text(hook)
    assert run(old, "khpor_ka", "--dry-run").splitlines() == ["jaba.toml", "src/lib.jaba"]
    assert not catalog.exists()
    run(old, "خپور_کړه", "--private")
    assert not (old / "RAN").exists()
    initial = catalog.read_bytes()
    run(old, "khpor_ka", "--private", error="J6023")
    run(new, "khpor_ka", "--private", JABA_OPERATOR="visitor", error="خاوند")
    run(root, "zerma", "band_ka", "marks", "1.0.0", "test",
        JABA_OPERATOR="visitor", error="خاوند")
    run(old, "khpor_ka", "--private", JABA_REGISTRY="https://unused.invalid", error="J6023")
    assert catalog.read_bytes() == initial
    guard = reg / "marks/.writing"
    guard.mkdir()
    run(new, "khpor_ka", "--private", error="بوخته")
    assert guard.is_dir() and catalog.read_bytes() == initial
    guard.rmdir()
    run(summary, "taza_ka")
    run(summary, "khpor_ka", "--private", JABA_OPERATOR="reporter")
    result = json.loads(run(root, "زېرمه", "لټون", "summ"))
    assert result["owner"] == "reporter" and result["schema"] == 1
    release = result["releases"]["1.0.0"]
    assert release["dependencies"] == {"marks": "^1"} and release["compiler"] == "0.6.0"
    assert release["info"] == tomllib.loads(info)
    assert not run(root, "zerma", "laton", "absent")
    # Install the initial graph. A preview can fill the cache but cannot commit it.
    lock = reader / "jaba.lock"
    run(reader, "تازه_کړه", "--dry-run")
    assert not lock.exists()
    run(reader, "taza_ka")
    original = lock.read_bytes()
    before = build(reader, "before")
    assert before == "marks 1.0.0 — ټول 80\n"
    # An index cannot replace an already pinned release with different bytes.
    replaced = index()
    replaced["audit"][0]["sha256"] = replaced["releases"]["1.0.0"]["sha256"] = "f"*64
    catalog.write_text(json.dumps(replaced))
    run(reader, "taza_ka", error="بدل شوے")
    assert lock.read_bytes() == original
    catalog.write_bytes(initial)
    run(new, "khpor_ka", "--private")
    blob = reg / "marks/1.1.0.tar.gz"
    archive = blob.read_bytes()
    digest = hashlib.sha256(archive).hexdigest()
    assert index()["releases"]["1.1.0"]["sha256"] == digest
    twin = root / "twin"
    twin.mkdir()
    run(new, "khpor_ka", "--private", JABA_REGISTRY=str(twin))
    assert (twin / "marks/1.1.0.tar.gz").read_bytes() == archive
    pristine = catalog.read_bytes()
    for bad in (archive[:len(archive)//2], archive[:-1] + bytes([archive[-1] ^ 1])):
        blob.write_bytes(bad)
        run(reader, "taza_ka", error="SHA-256")
        assert lock.read_bytes() == original and not (cache / digest).exists()
        assert build(reader, "recovered") == before
    blob.write_bytes(archive)
    for field, val in (("compiler", "99.0.0"), ("targets", ["other-host"])):
        data = index()
        item = data["releases"]["1.1.0"]
        (item["info"] if field == "targets" else item)[field] = val
        catalog.write_text(json.dumps(data))
        run(reader, "taza_ka")
        assert lock.read_bytes() == original
        catalog.write_bytes(pristine)
    data = index()
    data["releases"]["1.1.0"]["dependencies"] = {"unexpected": "^1"}
    catalog.write_text(json.dumps(data))
    run(reader, "taza_ka", error="J6023")
    assert not (cache / digest).exists() and lock.read_bytes() == original
    catalog.write_bytes(pristine)
    preview = run(reader, "taza_ka", "--dry-run")
    assert "1.0.0" in preview and "1.1.0" in preview and digest in preview
    assert lock.read_bytes() == original and build(reader, "unchanged") == before
    run(reader, "taza_ka")
    selected = lock.read_bytes()
    assert pinned(reader)["checksum"] == digest
    # Race six independent clients populating one empty cache.
    shared = root / "shared"
    clients = [shutil.copytree(examples / "client", root / str(i)) for i in range(6)]
    def resolve(client):
        run(client, "taza_ka", JABA_CACHE=str(shared))
        return (client / "jaba.lock").read_bytes()
    with ThreadPoolExecutor(max_workers=len(clients)) as pool:
        assert list(pool.map(resolve, clients)) == [selected] * len(clients)
    assert len(list(shared.iterdir())) == 2
    # Direct + transitive constraints, a cycle through the client and a missing version.
    exact = app("exact", 'marks="=1.0.0"\nsummary="^1"')
    run(exact, "taza_ka")
    assert pinned(exact)["version"] == "1.0.0"
    conflict = app("different", 'marks="^2"\nsummary="^1"')
    major = shutil.copytree(new, root / "major")
    for path in (major / "jaba.toml", major / "src/lib.jaba"):
        path.write_text(path.read_text().replace("1.1.0", "2.0.0"))
    run(major, "khpor_ka", "--private")
    message = run(conflict, "taza_ka", error="J6028")
    assert "summary -> marks ^1" in message and "different -> marks ^2" in message
    run(app("marks", 'summary="^1"'), "taza_ka", error="J6022")
    run(app("absent", 'marks="=1.9.9"'), "taza_ka", error="J6028")
    # A second app uses a direct dependency and an independent entry point.
    total = app("total")
    run(total, "shamil_ka", "marks", "--version", "^1")
    (total / "src/main.jaba").write_text("راوړه marks\nوليکه(marks.total([۱۲، ۱۸، ۷]))\n")
    assert pinned(total)["checksum"] == digest
    run(root, "زېرمه", "بند_کړه", "marks", "1.1.0", "review")
    assert index()["releases"]["1.1.0"]["withdrawn"] == "review"
    run(clients[0], "taza_ka")
    assert (clients[0] / "jaba.lock").read_bytes() == original
    run(root, "zerma", "band_ka", "marks", "1.0.0", "old")
    run(reader, "taza_ka", error="J6028")
    assert lock.read_bytes() == selected
    assert build(reader, "pinned") == "marks 1.1.0 — ټول 80\n"
    blob.write_bytes(b"interrupted")
    run(root, "zerma", "bya_ka", "marks", "1.1.0", "retry", error="SHA-256")
    blob.write_bytes(archive)
    run(root, "زېرمه", "بيا_کړه", "marks", "1.1.0", "verified")
    log = json.loads(run(root, "zerma", "tarikh", "marks"))
    assert [e["action"] for e in log] == ["publish"]*3 + ["withdraw"]*2 + ["restore"]
    assert log[-1]["sha256"] == digest and log[-1]["reason"] == "verified"
    run(reader, "taza_ka")
    assert lock.read_bytes() == selected
    # Remove every project output and the entire registry before rebuilding.
    reg.rename(root / "disconnected")
    for app_dir, result in ((reader, "marks 1.1.0 — ټول 80\n"), (total, "37\n")):
        fresh = root / ("fresh-" + app_dir.name)
        shutil.copytree(app_dir / "src", fresh / "src")
        for filename in ("jaba.toml", "jaba.lock"):
            shutil.copy(app_dir / filename, fresh)
        run(fresh, "wagora", "--locked", "--offline")
        assert build(fresh, "offline") == result
    assert not reg.exists()
print("Private lifecycle passed, 6 identical locks, 2 fresh disconnected builds, rollback verified")
