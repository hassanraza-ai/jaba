"""Check kit selection and recovery entirely offline with disposable fixtures."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import kit
from kit_manager import manage


def fixture(folder, digit):
    # Synthetic non-runnable inventory for failure injection only.
    for rel in kit.REQUIRED:
        path = folder / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(b"fixture")
    (folder / kit.CLI).chmod(0o755)
    info = dict(schema=1, id=f"0.9.0-dev.{digit * 12}-{kit.HOST}", host=kit.HOST,
                revision=digit * 40, compiler="0.6.0", server="0.6.0", protocol="LSP",
                files=kit.inventory(folder))
    (folder / kit.MANIFEST).write_text(json.dumps(info))
    return info["id"], kit.digest(folder / kit.MANIFEST)


def fails(*args, **kwargs):
    try:
        manage(*args, **kwargs)
    except (ValueError, OSError):
        return
    raise AssertionError("Unexpected success")


def test(work):
    store = work / "private"
    store.mkdir()
    config = store / "personal.toml"
    config.write_bytes(b"settings")
    a, b = work / "first", work / "second"
    one, sha1 = fixture(a, "1")
    two, sha2 = fixture(b, "2")
    fails(store, "update", source=a, digest=sha1)
    first = manage(store, "install", source=a, digest=sha1)
    assert first == store / one / kit.CLI
    fails(store, "rollback")
    fails(store, "select", "../outside")
    fails(store, "update", source=b, digest=sha1)
    state = store / "state.json"
    before = state.read_bytes()
    with patch("kit_manager.shutil.copytree", side_effect=OSError("copy interrupted")):
        fails(store, "update", source=b, digest=sha2)
    assert not (store / two).exists()
    with patch("kit_manager.os.replace", side_effect=OSError("selection interrupted")):
        fails(store, "update", source=b, digest=sha2)
    assert state.read_bytes() == before
    assert manage(store, "current") == first
    assert (store / two).is_dir()
    second = manage(store, "update", source=b, digest=sha2)
    assert second == store / two / kit.CLI
    fails(store, "uninstall", two)
    assert manage(store, "rollback") == first
    manage(store, "install", source=b, digest=sha2)
    assert manage(store, "current") == first
    assert manage(store, "select", two) == second
    extra = store / one / "user.toml"
    extra.write_bytes(b"personal")
    fails(store, "uninstall", one)
    fails(store, "rollback")
    assert extra.read_bytes() == b"personal"
    extra.unlink()
    manage(store, "uninstall", one)
    fails(store, "rollback")
    manage(store, "uninstall", two)
    assert not json.loads(manage(store, "list"))["kits"]
    assert config.read_bytes() == b"settings"
    assert kit.verify(a, sha1) and kit.verify(b, sha2)
    old = work / "beta1"
    fixture(old, "3")
    prior = old / kit.MANIFEST
    data = json.loads(prior.read_text())
    previous = "0.12.0-beta.1"
    data.update(compiler=previous, server=previous, id=f"{previous}-{kit.HOST}")
    prior.write_text(json.dumps(data))
    first_beta = manage(store, "install", source=old, digest=kit.digest(prior))
    assert manage(store, "current") == first_beta
    beta = work / "beta"
    fixture(beta, "4")
    for name in ("LICENSE", "LICENSING.md"):
        (beta / name).write_bytes((kit.REPO / name).read_bytes())
    metadata = beta / kit.MANIFEST
    data = json.loads(metadata.read_text())
    label = kit.kit_id(kit.BETA, data["revision"], kit.HOST)
    data.update(files=kit.inventory(beta), compiler=kit.BETA, server=kit.BETA, id=label)
    metadata.write_text(json.dumps(data))
    cli = manage(store, "update", source=beta, digest=kit.digest(metadata))
    assert cli != first_beta
    assert manage(store, "rollback") == first_beta
    assert manage(store, "select", label) == cli
    assert manage(store, "current") == cli
    assert manage(store, "update", source=b, digest=sha2) == second
    assert manage(store, "rollback") == cli
    record = state.read_bytes()
    check = json.loads(manage(store, "select", two, preview=True))
    assert check["current"] == label and check["kit"] == two and state.read_bytes() == record
    expected = kit.digest(metadata)
    missing = store / label / kit.RUNTIME
    missing.unlink()
    plan = json.loads(manage(store, "repair", source=beta, digest=expected, preview=True))
    assert plan["missing"] == [kit.RUNTIME] and not missing.exists()
    fails(store, "repair", source=a, digest=sha1)
    with patch("kit_manager.os.link", side_effect=OSError("disk full")):
        fails(store, "repair", source=beta, digest=expected)
    assert state.read_bytes() == record and not missing.exists()
    manage(store, "repair", source=beta, digest=expected)
    assert manage(store, "current") == cli
    missing.write_bytes(b"personal")
    fails(store, "repair", source=beta, digest=expected)
    assert missing.read_bytes() == b"personal"
    malformed = json.loads(state.read_bytes())
    malformed["kits"][label + "/.."] = sha1
    state.write_text(json.dumps(malformed))
    fails(store, "current")
    print("Interrupted update, selection, rollback, config and removal checks passed")


with tempfile.TemporaryDirectory(prefix="ژبه kits ") as temp:
    work = Path(temp)
    test(work)
    if len(sys.argv) > 1:
        source = Path(sys.argv[1]).resolve(strict=True)
        digest = kit.digest(source / kit.MANIFEST)
        root = work / "real"
        cli = manage(root, "install", source=source, digest=digest)
        assert manage(root, "current") == cli
        subprocess.run([sys.executable, cli.parents[1] / "scripts/editor_doctor.py",
                        "--compiler", cli, "--native"], check=True, cwd=work, timeout=90)
        if len(sys.argv) > 2:
            subprocess.run([sys.executable, "tests/upgrade07.py", cli, sys.argv[2]], check=True)
        manage(root, "uninstall", kit.verify(source, digest)["id"])
        assert not cli.exists()
