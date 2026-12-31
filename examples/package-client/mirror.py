"""Generate a new private mirror from just the three bundled library sources."""
import gzip
from hashlib import sha256
from io import BytesIO
import json
from pathlib import Path
import sys
import tarfile
import tomllib


def build(target):
    target.mkdir()
    indexes = {}
    for folder in ("original", "current", "summary"):
        source = Path(__file__).resolve().parent / folder
        package = tomllib.loads((source / "jaba.toml").read_text())["package"]
        name, version = package["name"], package["version"]
        if name not in ("marks", "summary") or version not in ("1.0.0", "1.1.0"):
            raise ValueError("Unexpected fixture identity")
        raw = BytesIO()
        with tarfile.open(fileobj=raw, mode="w", format=tarfile.USTAR_FORMAT) as archive:
            for relative in ("jaba.toml", "src/lib.jaba"):
                path = source / relative
                if path.is_symlink() or path.resolve() != path.absolute():
                    raise ValueError(relative)
                data = path.read_bytes()
                entry = tarfile.TarInfo(f"{name}-{version}/{relative}")
                entry.size = len(data)
                archive.addfile(entry, BytesIO(data))
        data = gzip.compress(raw.getvalue(), mtime=0)
        output = target / name
        output.mkdir(exist_ok=True)
        with (output / (version + ".tar.gz")).open("xb") as out:
            out.write(data)
        indexes.setdefault(name, {})[version] = sha256(data).hexdigest()
    for name, index in indexes.items():
        (target / name / "index.json").write_text(json.dumps(index, sort_keys=True) + "\n")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("mirror.py NEW_DIRECTORY")
    build(Path(sys.argv[1]))
