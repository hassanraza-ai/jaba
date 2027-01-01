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

# The manager may itself live inside an immutable, inventoried kit.
sys.dont_write_bytecode = True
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
    if "channel" in data:
        policy = data["channel"]
        if (not isinstance(policy, dict) or policy.get("name") not in ("development", "beta", "nightly")
                or type(policy.get("build")) is not int or policy["build"] < 1
                or not all(re.fullmatch("[0-9a-f]{64}", policy.get(key, "")) for key in ("root", "digest"))):
            raise ValueError("Invalid signed channel record")
    for name, digest in data["kits"].items():
        development = r"0\.9\.0-dev\.[a-f0-9]{12}-" + re.escape(kit.HOST)
        base = name.removesuffix("-complete") if kit.HOST == "linux-x86_64" else name
        if base not in {f"{v}-{kit.HOST}" for v in kit.SUPPORTED_BETAS} and not re.fullmatch(development, base):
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


def restore(root, source, digest, kits, preview):
    """Restore absent files only. An interruption leaves a resumable subset."""
    info = kit.verify(source, digest)
    name = info["id"]
    if kits.get(name) != digest:
        raise ValueError("Use the exact recorded kit and manifest digest")
    dest = root / name
    if dest.is_symlink() or not dest.is_dir():
        raise ValueError("Expected the installed kit directory")
    inventory = kit.inventory(dest)
    expected = dict(info["files"])
    expected[kit.MANIFEST] = digest
    manifest = dest / kit.MANIFEST
    if manifest.exists():
        inventory[kit.MANIFEST] = kit.digest(manifest)
    if any(expected.get(p) != sha for p, sha in inventory.items()):
        raise ValueError("Local changes preserved. Restore from a separate folder.")
    missing = sorted(expected.keys() - inventory.keys())
    if not preview:
        for rel in missing:
            target = dest / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            with tempfile.TemporaryDirectory(dir=root) as tmp:
                staged = Path(tmp) / "component"
                shutil.copy2(source / rel, staged, follow_symlinks=False)
                if staged.is_symlink() or kit.digest(staged) != expected[rel]:
                    raise ValueError("Source changed during repair")
                # Publish only complete files. Refuse any new occupant.
                os.link(staged, target)
        checked(root, name, digest)
    return json.dumps({"kit": name, "preview": preview, "missing": missing}, ensure_ascii=False)


def manage(root, action, name=None, source=None, digest=None, preview=False, policy=None):
    if source and root.resolve().is_relative_to(source.resolve()):
        raise ValueError("Keep the store outside the source kit")
    if action not in ("list", "install", "update", "current", "select", "uninstall", "rollback", "repair"):
        raise ValueError("Unknown operation")
    if action in ("install", "update", "repair") and (not source or not digest):
        raise ValueError("Provide a source and a trusted manifest digest")
    with locked(root):
        path = root / "state.json"
        state = read_state(path)
        kits = state["kits"]
        active = state["current"]
        if action == "repair":
            return restore(root, source, digest, kits, preview)
        if action == "list":
            return json.dumps(state, indent=2, sort_keys=True)
        if action in ("install", "update"):
            old = state.get("channel")
            if old:
                if not policy or (policy["name"], policy["root"]) != (old["name"], old["root"]):
                    raise ValueError("Use the original signed channel for this store")
                if policy["build"] < old["build"] or (policy["build"] == old["build"] and digest != old["digest"]):
                    raise ValueError("Rejected downgrade or reused channel build")
            elif policy and kits:
                raise ValueError("Use a dedicated empty store")
            if policy:
                if policy["digest"] != digest:
                    raise ValueError("Channel manifest changed")
                state["channel"] = policy
            if action == "update" and not active:
                raise ValueError("Install a kit first")
            if active:
                checked(root, active, kits[active])
            name = kit.verify(source, digest)["id"]
            if name in kits and kits[name] != digest:
                raise ValueError("Conflicting build for this revision")
            dest = root / name
            if preview:
                if name in kits or dest.exists() or dest.is_symlink():
                    checked(root, name, digest)
                return json.dumps({"action": action, "kit": name, "current": active,
                                   "select": action == "update" or active is None})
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
        if action == "uninstall" and name == active and len(kits) > 1:
            raise ValueError("Select another kit first")
        if preview:
            return json.dumps({"action": action, "kit": name, "current": active})
        if action == "uninstall":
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
        elif policy:
            save(path, state)
        return folder / kit.CLI


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--store", type=Path, default=Path.home() / ".jaba-kits")
    parser.add_argument("--preview", action="store_true", help="Check the request without changing kits or selection")
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("run").add_argument("arguments", nargs=argparse.REMAINDER)
    for action in ("install", "update", "repair"):
        cmd = commands.add_parser(action)
        cmd.add_argument("source", type=Path)
        cmd.add_argument("--sha256", required=True)
    for action in ("select", "uninstall"):
        commands.add_parser(action).add_argument("name")
    for action in ("current", "list", "rollback"):
        commands.add_parser(action)
    args = parser.parse_args()
    try:
        if args.action == "run":
            if args.preview:
                parser.error("Use current to inspect the active compiler")
            cli = manage(args.store.absolute(), "current")
            arguments = args.arguments
            if arguments[:1] == ["--"]:
                arguments = arguments[1:]
            os.execv(cli, [str(cli), *arguments])
        print(manage(args.store.absolute(), args.action, getattr(args, "name", None),
                     getattr(args, "source", None), getattr(args, "sha256", None), args.preview))
    except (OSError, ValueError, TypeError, KeyError) as exc:
        sys.exit(f"غلطي — {exc}")
