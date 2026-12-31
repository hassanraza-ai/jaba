"""Pack one optional example or install its verified sources in a new directory."""

import argparse
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import tomllib
from zipfile import BadZipFile, ZipFile, ZipInfo, ZIP_STORED

ROOT = Path(__file__).resolve().parents[1]
LIMIT = 1024 * 1024
EXTRAS = {
    "frames": ["provider.py", "requirements.txt"],
    "editor": ["editor.py"],
    "ledger": ["provider.py", "requirements.txt", "schedule.py", "entries.txt"],
}


def members(name):
    names = ["README.md", "jaba.toml", "src/main.jaba", *EXTRAS[name]]
    paths = [f"examples/{name}/{path}" for path in names] + [f"tests/{name}.py"]
    if name == "frames":
        paths.append("examples/roster/storage/expected.json")
    return sorted(paths)


def pack(name, output):
    buf = BytesIO()
    with ZipFile(buf, "w") as archive:
        for path in members(name):
            source = ROOT / path
            if source.resolve(strict=True) != source or not source.is_file():
                raise ValueError("Expected an ordinary source file")
            data = source.read_bytes()
            if path == "examples/editor/README.md":
                data = data.replace(b"](../../.github/workflows/",
                                    b"](https://github.com/hassanraza-ai/jaba/blob/main/.github/workflows/")
            archive.writestr(ZipInfo(path), data)
    blob = buf.getvalue()
    if len(blob) > LIMIT:
        raise ValueError("Source kit exceeds 1 MiB")
    with output.open("xb") as stream:
        stream.write(blob)
    return sha256(blob).hexdigest()


def install(name, path, destination, digest):
    if destination.exists() or destination.is_symlink():
        raise ValueError("Choose a new destination")
    if path.is_symlink() or not path.is_file():
        raise ValueError("Expected a regular archive")
    with path.open("rb") as stream:
        blob = stream.read(LIMIT + 1)
    if len(blob) > LIMIT or sha256(blob).hexdigest() != digest:
        raise ValueError("Check the archive size and trusted SHA-256")
    files = members(name)
    with ZipFile(BytesIO(blob)) as archive:
        items = archive.infolist()
        if sorted(i.orig_filename for i in items) != files:
            raise ValueError("Unexpected or missing provider files")
        if any(i.compress_type != ZIP_STORED or i.flag_bits & 1
               or i.file_size != i.compress_size for i in items):
            raise ValueError("Expected plain stored sources")
        if sum(i.file_size for i in items) > LIMIT:
            raise ValueError("Expanded sources exceed 1 MiB")
        contents = {member: archive.read(member) for member in files}
    manifest = tomllib.loads(contents[f"examples/{name}/jaba.toml"].decode("utf-8"))
    package = manifest["package"]
    if package["name"] != name or package["entry"] != "src/main.jaba":
        raise ValueError("Unexpected project identity or entry")
    # Write exactly the allowlist, ignoring any archived ownership or mode.
    with TemporaryDirectory(dir=destination.parent) as d:
        staged = Path(d) / "source"
        for member, data in contents.items():
            out = staged / member
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(data)
        if destination.exists() or destination.is_symlink():
            raise ValueError("Destination appeared during installation")
        staged.rename(destination)
    return destination / "examples" / name


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    for action in ("pack", "install"):
        command = commands.add_parser(action)
        command.add_argument("name", choices=sorted(EXTRAS))
        command.add_argument("archive", type=Path)
        if action == "install":
            command.add_argument("destination", type=Path)
            command.add_argument("--sha256", required=True)
    args = parser.parse_args()
    try:
        if args.action == "pack":
            print(pack(args.name, args.archive))
        else:
            print(install(args.name, args.archive, args.destination, args.sha256))
    except (OSError, ValueError, KeyError, BadZipFile, RuntimeError) as exc:
        sys.exit(f"غلطي — {exc}")


if __name__ == "__main__":
    main()
