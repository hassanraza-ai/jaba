"""Manage offline Jaba kits in a private, single-user directory."""
import argparse
from contextlib import contextmanager
import json
import os
from pathlib import Path
import re
import shutil
import sys
import tempfile

import kit


@contextmanager
def locked(root):
    root.mkdir(mode=0o700, parents=True, exist_ok=True)
    if root.is_symlink() or not root.is_dir():
        raise ValueError("Choose a private directory")
    # An OS lock is automatically released if the process is interrupted.
    with (root / ".lock").open("a+b") as stream:
        if os.name == "nt":
            import msvcrt
            stream.seek(0)
            msvcrt.locking(stream.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl
            fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield


def read_state(path):
    if not path.exists():
        return {"schema": 1, "current": None, "previous": None, "kits": {}}
    data = json.loads(path.read_text(encoding="utf-8"))
    if data["schema"] != 1 or not isinstance(data["kits"], dict):
        raise ValueError("Unsupported installation record")
    for name, digest in data["kits"].items():
        if name != f"{kit.BETA}-{kit.HOST}" and not re.fullmatch(r"0\.9\.0-dev\.[a-f0-9]{12}-" + re.escape(kit.HOST), name):
            raise ValueError("Invalid kit ID")
        if not re.fullmatch("[0-9a-f]{64}", digest):
            raise ValueError("Invalid manifest digest")
    for key in ("current", "previous"):
        if data[key] is not None and data[key] not in data["kits"]:
            raise ValueError("Unknown kit in selection")
    return data


def save(path, data):
    # All referenced kits must already be complete before this one commit.
    with tempfile.TemporaryDirectory(dir=path.parent) as tmp:
        pending = Path(tmp) / "state"
        with pending.open("x", encoding="utf-8") as stream:
            json.dump(data, stream, sort_keys=True, indent=2)
            stream.write("\n")
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(pending, path)


def checked(root, name, digest):
    folder = root / name
    if kit.verify(folder, digest)["id"] != name or not os.access(folder / kit.CLI, os.X_OK):
        raise ValueError("Kit identity or executable mode mismatch")
    return folder


def manage(root, action, name=None, source=None, digest=None):
    if source and root.resolve().is_relative_to(source.resolve()):
        raise ValueError("Keep the store outside the source kit")
    with locked(root):
        path = root / "state.json"
        state = read_state(path)
        kits = state["kits"]
        active = state["current"]
        if action == "list":
            return json.dumps(state, indent=2, sort_keys=True)
        if action in ("install", "update"):
            if action == "update" and not active:
                raise ValueError("Install a kit first")
            if active:
                checked(root, active, kits[active])
            name = kit.verify(source, digest)["id"]
            if name in kits and kits[name] != digest:
                raise ValueError("Conflicting build for this revision")
            dest = root / name
            if name not in kits and not dest.exists() and not dest.is_symlink():
                with tempfile.TemporaryDirectory(dir=root) as tmp:
                    staged = Path(tmp) / name
                    shutil.copytree(source, staged, symlinks=True)
                    checked(Path(tmp), name, digest)
                    staged.rename(dest)
            # A prior interrupted operation may have completed the copy.
            checked(root, name, digest)
            kits[name] = digest
            if active and action == "install":
                save(path, state)
                return dest
        elif action == "current":
            name = active
        elif action == "rollback":
            name = state["previous"]
        if not name or name not in kits:
            raise ValueError("No matching installed kit")
        folder = checked(root, name, kits[name])
        if action == "uninstall":
            if name == active and len(kits) > 1:
                raise ValueError("Select another kit first")
            for key in ("current", "previous"):
                if state[key] == name:
                    state[key] = None
            del kits[name]
            save(path, state)
            shutil.rmtree(folder)
            return "Removed " + name
        if active != name:
            state["previous"], state["current"] = active, name
            save(path, state)
        return folder / kit.CLI


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--store", type=Path, default=Path.home() / ".jaba-kits")
    commands = parser.add_subparsers(dest="action", required=True)
    for action in ("install", "update"):
        cmd = commands.add_parser(action)
        cmd.add_argument("source", type=Path)
        cmd.add_argument("--sha256", required=True)
    for action in ("select", "uninstall"):
        commands.add_parser(action).add_argument("name")
    for action in ("current", "list", "rollback"):
        commands.add_parser(action)
    args = parser.parse_args()
    try:
        print(manage(args.store.absolute(), args.action, getattr(args, "name", None),
                     getattr(args, "source", None), getattr(args, "sha256", None)))
    except (OSError, ValueError, TypeError, KeyError) as exc:
        sys.exit(f"غلطي — {exc}")
