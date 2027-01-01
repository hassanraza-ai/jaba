"""Disposable signed metadata only. No project or publisher keys are involved."""
from datetime import datetime, timedelta, timezone
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from unittest.mock import patch

from securesystemslib.signer import CryptoSigner
from tuf.api import exceptions
from tuf.api.metadata import Metadata, MetaFile, Root, Snapshot, TargetFile, Targets, Timestamp

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from signed_import import check, kit, manage

future = datetime.now(timezone.utc) + timedelta(days=1)
past = future - timedelta(days=2)
roles = ("root", "snapshot", "timestamp", "targets")
keys = {role: CryptoSigner.generate_ed25519() for role in roles}


def sign(item):
    obj = Metadata(item)
    obj.sign(keys[item.type])
    return obj.to_bytes()


def trusted(version=1):
    data = Root(version=version, expires=future)
    for role, signer in keys.items():
        data.add_key(signer.public_key, role)
    return sign(data)


def fixture(folder, digit):
    for name in kit.REQUIRED:
        file = folder / name
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(b"synthetic")
    (folder / kit.CLI).chmod(0o755)
    rev = digit * 40
    info = dict(id=kit.kit_id("0.6.0", rev, kit.HOST), revision=rev, host=kit.HOST,
                schema=1, compiler="0.6.0", server="0.6.0", protocol="LSP", files=kit.inventory(folder))
    (folder / kit.MANIFEST).write_text(json.dumps(info))
    return folder


def publish(src, version, build, expires=future, channel="development", host=kit.HOST):
    raw = (src / kit.MANIFEST).read_bytes()
    name = f"{channel}/{host}/{kit.MANIFEST}"
    target = TargetFile.from_data(name, raw, ["sha256"])
    target.unrecognized_fields["custom"] = dict(channel=channel, host=host, scope="private",
                                                 id=json.loads(raw)["id"], build=build)
    targets = sign(Targets(version=version, expires=future, targets={name: target}))
    snapshot = sign(Snapshot(version=version, expires=future,
                             meta={"targets.json": MetaFile.from_data(version, targets, ["sha256"])}))
    stamp = sign(Timestamp(version=version, expires=expires,
                           snapshot_meta=MetaFile.from_data(version, snapshot, ["sha256"])))
    for filename, raw in [(f"{version}.targets.json", targets),
                          (f"{version}.snapshot.json", snapshot), ("timestamp.json", stamp)]:
        (mirror / filename).write_bytes(raw)


def reject(*args, **kwargs):
    try:
        check(*args, **kwargs)
    except (ValueError, OSError, exceptions.RepositoryError, exceptions.DownloadError,
            subprocess.CalledProcessError):
        return
    raise AssertionError("Unexpectedly trusted a rejected update")


with tempfile.TemporaryDirectory(prefix="Jaba update ") as tmp:
    base = Path(tmp)
    mirror = base / "mirror"
    mirror.mkdir()
    store = base / "private"
    root = trusted()
    pin = hashlib.sha256(root).hexdigest()
    args = store, mirror, root, pin
    first, second = fixture(base / "one", "1"), fixture(base / "two", "2")
    state = store / "kits/state.json"
    publish(first, 1, 10)
    reject(store, mirror, root, "0"*64, first, "development")
    reject(*args, first, "beta")
    reject(*args, second, "development")
    assert check(*args, first, "development")["build"] == 10 and not state.exists()
    # Never run the synthetic binary. A separate optional test below uses a real kit.
    with patch("signed_import.subprocess.run", side_effect=subprocess.CalledProcessError(1, "doctor")):
        reject(*args, first, "development", True)
        assert not state.exists()
    with patch("signed_import.subprocess.run") as doctor:
        check(*args, first, "development", True)
        publish(second, 2, 11)
        check(*args, second, "development", True)
        assert doctor.call_count == 2
        manage(store / "kits", "rollback")
        saved = state.read_bytes()
        assert json.loads(saved)["channel"]["build"] == 11
        publish(first, 3, 10)
        reject(*args, first, "development", True)
        publish(first, 4, 11)
        reject(*args, first, "development", True)
        publish(first, 5, 12, expires=past)
        reject(*args, first, "development", True)
        publish(first, 1, 10)
        reject(*args, first, "development", True)
        publish(first, 6, 12, host="wrong-platform")
        reject(*args, first, "development", True)
        publish(first, 7, 12)
        reject(*args, first, "nightly", True)
        altered = mirror / "7.targets.json"
        altered.write_bytes(altered.read_bytes() + b" ")
        reject(*args, first, "development", True)
        publish(first, 8, 12)
        (mirror / "timestamp.json").unlink()
        reject(*args, first, "development", True)
        assert state.read_bytes() == saved and doctor.call_count == 2
    try:
        manage(store / "kits", "update", source=first, digest=kit.digest(first / kit.MANIFEST))
    except ValueError:
        pass
    else:
        raise AssertionError("Unsigned update accepted")
    assert state.read_bytes() == saved
    # Replace the targets key through a new root signed by the original root role.
    previous_signer = keys["targets"]
    keys["targets"] = CryptoSigner.generate_ed25519()
    (mirror / "2.root.json").write_bytes(trusted(2))
    publish(second, 9, 12)
    assert check(*args, second, "development")["build"] == 12
    current_signer = keys["targets"]
    keys["targets"] = previous_signer
    publish(first, 10, 13)
    reject(*args, first, "development")
    assert state.read_bytes() == saved
    keys["targets"] = current_signer
    if len(sys.argv) == 2:
        real = Path(sys.argv[1]).resolve(strict=True)
        publish(real, 11, 13)
        result = check(*args, real, "development", True)
        assert json.loads(state.read_bytes())["current"] == result["kit"]
        cli = manage(store / "kits", "current")
        subprocess.run([cli, "halat", "--native"], cwd=base, check=True, timeout=60)
    print("TUF local import, wrong root, channel, stale build, expiry, tamper and retained rollback passed")
