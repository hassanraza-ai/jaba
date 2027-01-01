"""Preview a Jaba client merge into an existing private profile. Python 3.11+."""
import argparse
import difflib
import json
import os
from pathlib import Path
import stat
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
NAMES = {"helix": "languages.toml", "sublime": "LSP.sublime-settings"}


def strict_object(pairs):
    if len(pairs) != len(dict(pairs)):
        raise ValueError("Duplicate settings keys")
    return dict(pairs)


def merge(client, original):
    example = (HERE / client / NAMES[client]).read_bytes()
    text = original.decode("utf-8")
    if client == "helix":
        config = tomllib.loads(text)
        if "jaba" in config.get("language-server", {}) or any(
                row.get("name") == "jaba" for row in config.get("language", [])):
            raise ValueError("Existing Jaba settings preserved")
        combined = original + b"\n" + example
        result = tomllib.loads(combined.decode("utf-8"))
        if result["language"][-1]["name"] != "jaba":
            raise ValueError("Unexpected language structure")
        return combined
    data = json.loads(text, object_pairs_hook=strict_object)
    clients = data.setdefault("clients", {})
    if "jaba" in clients:
        raise ValueError("Existing Jaba settings preserved")
    clients.update(json.loads(example)["clients"])
    return (json.dumps(data, indent=2, ensure_ascii=False, allow_nan=False) + "\n").encode()


def configure(client, target, operation, apply=False):
    if not target.is_absolute() or target.name != NAMES[client] or ".." in target.parts:
        raise ValueError("Use the absolute path of the existing settings file")
    meta = target.lstat()
    if target.parent.resolve() != target.parent or not stat.S_ISREG(meta.st_mode):
        raise ValueError("Use a regular settings file without symbolic links")
    if meta.st_nlink != 1 or meta.st_size > 2**20:
        raise ValueError("Use an unshared settings file under 1 MiB")
    before = target.read_bytes()
    backup = target.with_name("." + target.name + ".jaba-backup")
    if backup.is_symlink() or (backup.exists() and (not backup.is_file() or backup.stat().st_size > 2**20)):
        raise ValueError("Unexpected backup path")
    prior = backup.read_bytes() if backup.exists() else None
    if prior is not None:
        expected = merge(client, prior)
        if before not in (prior, expected):
            raise ValueError("User edits preserved. Compare settings with " + str(backup))
        after = expected if operation == "connect" else prior
    elif operation == "connect":
        after = merge(client, before)
    else:
        raise ValueError("No managed backup")
    print(target, "→", backup)
    if after == before:
        print("No changes")
        return
    print("".join(difflib.unified_diff(before.decode().splitlines(True), after.decode().splitlines(True),
                                       fromfile="current", tofile=operation, n=0)), end="")
    if not apply:
        return
    with tempfile.TemporaryDirectory(dir=target.parent) as tmp:
        staged = Path(tmp) / "settings"
        staged.write_bytes(after)
        staged.chmod(stat.S_IMODE(meta.st_mode) & 0o777)
        if prior is None:
            saved = Path(tmp) / "original"
            saved.write_bytes(before)
            saved.chmod(0o600)
            os.link(saved, backup)
        if (target.is_symlink() or
                not os.path.samestat(meta, target.stat()) or target.read_bytes() != before):
            raise ValueError("Profile changed during preview. Inspect the backup")
        os.replace(staged, target)
    if operation == "disconnect" and not backup.is_symlink() and backup.read_bytes() == after:
        backup.unlink()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("client", choices=NAMES)
    parser.add_argument("operation", choices=["connect", "disconnect"])
    parser.add_argument("settings", type=Path)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    try:
        configure(args.client, args.settings, args.operation, args.apply)
    except (AttributeError, KeyError, OSError, TypeError, ValueError) as error:
        sys.exit(f"غلطي — {error}")
