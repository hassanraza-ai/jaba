"""Build or verify a private offline Zed test folder from the locked component."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1] / "editors/zed"
HOST = "wasm32-wasip2"
RECORD = "private-zed.json"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def inventory(folder):
    items = {}
    if folder.is_symlink() or not folder.is_dir():
        raise ValueError("Select a real component folder")
    for file in sorted(folder.rglob("*")):
        if file.is_symlink() or not (file.is_file() or file.is_dir()):
            raise ValueError("Unexpected link or special file")
        if file.is_file() and file != folder / RECORD:
            items[file.relative_to(folder).as_posix()] = digest(file)
    return items


def verify(folder, expected):
    files = inventory(folder)
    index = folder / RECORD
    if digest(index) != expected:
        raise ValueError("Wrong private component digest")
    report = json.loads(index.read_bytes())
    manifest = tomllib.loads((folder / "jaba/extension.toml").read_text(encoding="utf-8"))
    if (report["files"] != files or report["private"] is not True or manifest["id"] != "jaba"
            or (folder / "jaba/LICENSE").read_bytes() != (ROOT.parents[1] / "LICENSE").read_bytes()
            or manifest["version"] != report["version"] or not report["dependencies"]
            or (folder / "jaba/extension.wasm").read_bytes()[:8] != b"\0asm\x0d\0\x01\0"):
        raise ValueError("Unexpected Zed component metadata or contents")
    for name, dependency in report["dependencies"].items():
        if not dependency["license"] or not dependency["texts"] or any(
                path not in files or not path.startswith("notices/") for path in dependency["texts"]):
            raise ValueError("Missing dependency terms for " + name)


def repository_notices(upstream, stage):
    # The locked crate archives omit these repository-level licenses.
    commit = json.loads((upstream / ".cargo_vcs_info.json").read_bytes())["git"]["sha1"]
    files = ["LICENSE-APACHE"]
    if commit == "ceb4475d237b0296a3ddb946e0337fb658743ccc":
        files.append("LICENSE-MIT-cargo-auditable")
    elif commit in ("3b3e1ac6c309c807a956ffffb8276a621a0a50fa", "d8994a329a74f6eb96c080b42765e42af6ef5be6"):
        files.extend(["LICENSE-MIT-bytecodealliance", "LICENSE-Apache-2.0_WITH_LLVM-exception"])
    else:
        raise ValueError("Review missing license text at upstream revision " + commit)
    result = []
    for name in files:
        raw = Path(__file__).with_name("zed-notices").joinpath(name).read_bytes()
        if name.endswith("LLVM-exception"):
            raw += b"\n"  # restore the upstream trailing blank line
        path = stage / "notices/upstream" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        result.append(path.relative_to(stage).as_posix())
    return result


def build(destination):
    if destination.exists() or destination.is_symlink() or destination.resolve().is_relative_to(ROOT):
        raise ValueError("Use a new destination outside the source tree")
    subprocess.run(["git", "diff", "--quiet", "HEAD", "--", "."], cwd=ROOT, check=True)
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    subprocess.run(["cargo", "build", "--release", "--locked", "--offline", "--target", HOST],
                   cwd=ROOT, check=True)
    packages = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version=1",
                          "--locked", "--offline", "--filter-platform", HOST], cwd=ROOT))
    artifact = Path(packages["target_directory"]) / HOST / "release/jaba_zed.wasm"
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as tmp:
        stage = Path(tmp) / "stage"
        payload = stage / "jaba"
        payload.mkdir(parents=True)
        shutil.copyfile(ROOT.parents[1] / "LICENSE", payload / "LICENSE")
        shutil.copyfile(artifact, payload / "extension.wasm")
        shutil.copyfile(ROOT / "extension.toml", payload / "extension.toml")
        shutil.copytree(ROOT / "languages", payload / "languages", symlinks=True)
        manifest = tomllib.loads((payload / "extension.toml").read_text(encoding="utf-8"))
        dependencies = {}
        for item in packages["packages"]:
            if not item["source"]:
                continue
            label = item["name"] + "-" + item["version"]
            upstream = Path(item["manifest_path"]).parent
            texts = []
            for path in sorted(upstream.iterdir()):
                if path.is_file() and path.name.upper().startswith(("LICEN", "NOTICE", "COPY")):
                    dest = stage / "notices" / label / path.name
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(path, dest)
                    texts.append(dest.relative_to(stage).as_posix())
            if not texts:
                texts = repository_notices(upstream, stage)
            dependencies[label] = dict(license=item["license"], texts=texts)
        record = dict(private=True, version=manifest["version"], revision=revision,
                      files=inventory(stage), dependencies=dependencies)
        index = stage / RECORD
        index.write_text(json.dumps(record, sort_keys=True, indent=2) + "\n", encoding="utf-8")
        expected = digest(index)
        verify(stage, expected)
        stage.rename(destination)
        return expected


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["build", "verify"])
    parser.add_argument("folder", type=Path)
    parser.add_argument("--sha256")
    args = parser.parse_args()
    if args.action == "build":
        print(build(args.folder))
    elif args.sha256:
        verify(args.folder, args.sha256)
    else:
        parser.error("Provide an independently recorded --sha256 for verification")
