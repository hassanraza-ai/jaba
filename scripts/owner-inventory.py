"""List tracked dependency inputs offline and optionally inspect a native notice tree."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def entries(path):
    text = path.read_text(encoding="utf-8")
    if path.name == "Cargo.lock":
        for pkg in tomllib.loads(text)["package"]:
            if "source" in pkg:
                yield pkg["name"], pkg["version"], pkg["checksum"], None
    elif path.name == "package-lock.json":
        for name, pkg in json.loads(text)["packages"].items():
            if name:
                yield name, pkg["version"], pkg["integrity"], pkg["license"]
    else:
        for line in text.splitlines():
            pin = line.partition("#")[0].strip()
            if pin:
                match = re.fullmatch(r"([\w.-]+(?:\[[\w,.-]+\])?)==([\w.+-]+)", pin)
                if not match:
                    raise ValueError(f"Review unrecognized pin in {path}: {pin}")
                yield *match.groups(), None, None


def inventory():
    paths = subprocess.check_output(
        ["git", "ls-files", "-z", "--", "*Cargo.lock", "*package-lock.json",
         "*requirements.txt"], cwd=ROOT
    ).decode().split("\0")
    result = {}
    for name in sorted(filter(None, paths)):
        rows = []
        for package, version, checksum, license_id in entries(ROOT / name):
            if not package or not version or (name.endswith(".lock") and not checksum):
                raise ValueError(f"Incomplete entry in {name}: {package}")
            if name.endswith(".json") and not (checksum and license_id):
                raise ValueError(f"Missing npm integrity or license in {name}: {package}")
            rows.append(dict(package=package, version=version, integrity=checksum,
                             license=license_id))
        if not rows:
            raise ValueError(f"No dependencies in {name}")
        result[name] = rows
    return result


def check_notices(root, packages):
    locked = {(p["package"], p["version"]) for p in packages}
    seen = set()
    for row in (root / "DEPENDENCIES.txt").read_text(encoding="utf-8").splitlines():
        name, version, license_id = row.split(maxsplit=2)
        key = name, version
        if key not in locked or key in seen or license_id == "None":
            raise ValueError(f"Review native notice entry: {row}")
        seen.add(key)
        folder = root / f"{name}-{version}"
        if not any(p.is_file() and p.stat().st_size and
                   p.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT"))
                   for p in folder.rglob("*")):
            raise ValueError(f"Missing notice text in {folder}")
    rust = root / "rust"
    copyright_file = rust / "COPYRIGHT-library.html"
    if not seen or not copyright_file.is_file() or not copyright_file.stat().st_size:
        raise ValueError("Empty native index or missing Rust library copyright")
    if not any(p.is_file() and p.stat().st_size and p != copyright_file for p in rust.rglob("*")):
        raise ValueError("Empty native index or missing Rust notices")
    print(f"Checked {len(seen)} indexed native dependencies and Rust notice presence")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    output = parser.add_mutually_exclusive_group()
    output.add_argument("--json", action="store_true", help="print all entries with lock metadata")
    parser.add_argument("--expect", help="fail if the inventory SHA-256 differs")
    output.add_argument("--native-notices", type=Path, help="directory produced by scripts/notices.py")
    args = parser.parse_args()
    data = inventory()
    encoded = json.dumps(data, sort_keys=True, indent=2) + "\n"
    digest = hashlib.sha256(encoded.encode()).hexdigest()
    if args.json:
        print(encoded, end="")
    else:
        for path, rows in data.items():
            print(path, len(rows))
        print("Inventory SHA-256", digest)
    if args.expect and digest != args.expect:
        raise SystemExit("Dependency inventory changed. Review the JSON before updating evidence.")
    if args.native_notices:
        check_notices(args.native_notices, data["Cargo.lock"])


if __name__ == "__main__":
    main()
