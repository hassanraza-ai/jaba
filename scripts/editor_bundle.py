"""Assemble a private VSIX and tracked source adapters. No publisher access."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from zipfile import ZipFile

REPO = Path(__file__).resolve().parents[1]
EDITOR = REPO / "editors/vscode"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def assemble(vsix, output):
    package = read(EDITOR / "package.json")
    lock = read(EDITOR / "package-lock.json")
    version = package["version"]
    if not package["private"] or lock["packages"][""]["version"] != version:
        raise ValueError("Check private extension metadata and lock")
    if output.exists() or output.is_symlink():
        raise ValueError("Choose a new output directory")
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPO, text=True).strip()
    subprocess.run(["git", "diff", "--exit-code", "--quiet", "HEAD", "--", "editors"],
                   check=True, cwd=REPO)
    paths = subprocess.check_output(["git", "ls-files", "-z", "--", "editors"], cwd=REPO)
    with tempfile.TemporaryDirectory(dir=output.parent) as folder:
        stage = Path(folder) / "bundle"
        for name in ("LICENSE", "LICENSING.md"):
            stage.mkdir(exist_ok=True)
            shutil.copyfile(REPO / name, stage / name)
        for raw in paths.split(b"\0"):
            if not raw:
                continue
            name = Path(raw.decode())
            src = REPO / name
            if src.is_symlink() or not src.is_file():
                raise ValueError(f"Expected regular adapter file {name}")
            (stage / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, stage / name)
        candidate = stage / f"{package['name']}-{version}-{revision[:12]}.vsix"
        shutil.copyfile(vsix, candidate)
        notices = {}
        with ZipFile(candidate) as archive:
            if archive.testzip() or len(set(archive.namelist())) != len(archive.namelist()):
                raise ValueError("Invalid VSIX")
            if (package.get("license") != "Apache-2.0"
                    or archive.read("extension/LICENSE.txt") != (stage / "LICENSE").read_bytes()):
                raise ValueError("Missing or stale Jaba license")
            for path in (stage / "editors/vscode").iterdir():
                if path.suffix in (".js", ".json") and path.name != "package-lock.json":
                    if archive.read("extension/" + path.name) != path.read_bytes():
                        raise ValueError(f"Stale VSIX content: {path.name}")
            for name, dep in lock["packages"].items():
                if not name:
                    continue
                manifest = json.loads(archive.read(f"extension/{name}/package.json"))
                if manifest["version"] != dep["version"] or manifest["license"] != dep["license"]:
                    raise ValueError(f"Unmatched dependency {name}")
                dest = stage / "notices" / name.removeprefix("node_modules/")
                dest.mkdir(parents=True)
                for path in (EDITOR / name).iterdir():
                    if path.name.lower().startswith(("license", "licence", "notice", "copying")):
                        if path.is_file() and not path.is_symlink():
                            shutil.copyfile(path, dest / path.name)
                if not any(dest.iterdir()):
                    raise ValueError(f"Missing upstream notices: {name}")
                notices[manifest["name"]] = [dep["version"], dep["license"]]
        record = {
            "revision": revision, "vsix": candidate.name, "engine": package["engines"]["vscode"],
            "private": True, "project_license": package["license"], "dependencies": notices,
            "compiler": "Use the development compiler at this revision",
        }
        (stage / "bundle.json").write_text(json.dumps(record, indent=2, sort_keys=True) + "\n")
        files = sorted(p for p in stage.rglob("*") if p.is_file())
        sums = "".join(f"{digest(p)}  {p.relative_to(stage).as_posix()}\n" for p in files)
        (stage / "SHA256SUMS").write_text(sums, encoding="utf-8")
        subprocess.run(["sha256sum", "--quiet", "-c", "SHA256SUMS"], cwd=stage, check=True)
        print(candidate.name, digest(candidate), len(notices), "dependency notices", len(files), "files")
        stage.rename(output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("vsix", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    assemble(args.vsix, args.output)
