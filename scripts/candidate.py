"""Local unsigned candidate rehearsal. No remote operations, tagging or deployment."""

import argparse
from hashlib import sha256
from html.parser import HTMLParser
import io
import json
import os
from pathlib import Path
import platform
import re
import runpy
import subprocess
import sys
import tarfile
import tempfile
from urllib.parse import unquote, urlsplit

import kit

REPO = Path(__file__).resolve().parents[1]
PAGES = "ca43c257297adba12fc2426eae563f289821268d"
LEGACY = "42c1eec9a93121457f4acc26d74852e532e88f211add136bfdd906fa91805b69"


def require(ok, message):
    if not ok:
        raise ValueError(message)


def capture(*args, cwd=REPO):
    return subprocess.check_output(args, cwd=cwd, timeout=120)


def write(path, data):
    path.write_text(json.dumps(data, indent=2, sort_keys=True, ensure_ascii=False) + "\n",
                    encoding="utf-8")


def export(revision, dest):
    require(re.fullmatch("[0-9a-f]{40}", revision), "Use a full commit ID")
    require(not dest.exists() and not dest.is_symlink(), "Choose a new directory")
    require(capture("git", "cat-file", "-t", revision).strip() == b"commit", "Expected a commit")
    raw = capture("git", "archive", "--format=tar", revision)
    dest.mkdir(parents=True)
    with tarfile.open(fileobj=io.BytesIO(raw)) as package:
        require(all(item.isfile() or item.isdir() for item in package), "Unexpected archive member")
        package.extractall(dest, filter="data")
    return dict(revision=revision, archive=sha256(raw).hexdigest(),
                tree=capture("git", "rev-parse", revision + "^{tree}").decode().strip())


def prepare(revision, dest):
    require(not dest.exists() and not dest.is_symlink(), "Choose a fresh build root")
    source = dest / "source"
    info = export(revision, source)
    info["files"] = sources(source)
    write(dest / "source.json", info)
    print(kit.digest(dest / "source.json"), "source.json")


def sources(base):
    files = {}
    for directory, children, names in os.walk(base):
        relative = Path(directory).relative_to(base)
        for child in children:
            require(not (base / relative / child).is_symlink(), "Unexpected directory link")
        if relative == Path("."):
            children[:] = [name for name in children if name not in ("target", "dist")]
        for name in names:
            rel = relative / name
            path = base / rel
            require(path.is_file() and not path.is_symlink(), f"Unexpected source entry {rel}")
            if rel.parts[-2:-1] == ("__pycache__",) and rel.suffix == ".pyc":
                continue
            files[rel.as_posix()] = kit.digest(path)
    return files


def check_source(root, expected):
    index = root / "source.json"
    require(not index.is_symlink() and kit.digest(index) == expected, "Source index mismatch")
    info = json.loads(index.read_bytes())
    base = root / "source"
    require(base.is_dir() and not base.is_symlink(), "Bad source root")
    require(sources(base) == info.pop("files"), "Source snapshot changed")
    return info


def check_notices(source, notices):
    # The source archive has no Git index. Use the pinned native lock directly.
    review = runpy.run_path(str(source / "scripts/owner-inventory.py"))
    rows = [dict(package=name, version=version)
            for name, version, _, _ in review["entries"](source / "Cargo.lock")]
    review["check_notices"](notices, rows)


def assemble(root, expected):
    root = root.resolve(strict=True)
    source = root / "source"
    info = check_source(root, expected)
    out = root / "results"
    require(not out.exists() and not out.is_symlink(), "Keep prior results separate")
    require((source / "dist/site/index.html").is_file(), "Build the strict guide first")
    require(not (source / "dist/site").is_symlink(), "Unexpected guide link")
    for name in [Path(kit.CLI).name, Path(kit.RUNTIME).name]:
        binary = source / "target/release" / name
        require(binary.is_file() and binary.resolve() == binary, "Expected local release files")
    with tempfile.TemporaryDirectory(dir=root) as d:
        work = Path(d)
        notices = work / "notices"
        staged = work / "kit"
        packages = work / "packages"

        def script(name, *args):
            subprocess.run([sys.executable, "-B", "scripts/" + name + ".py", *args],
                           check=True, cwd=source, timeout=300)

        script("notices", notices)
        check_notices(source, notices)
        script("kit", "stage", staged, "--build", "target/release",
               "--revision", info["revision"], "--notices", notices)
        digest = kit.digest(staged / kit.MANIFEST)
        data = kit.verify(staged, digest)
        script("ubuntu_package", staged, packages, "--sha256", digest)
        require(info == check_source(root, expected), "Source changed during packaging")
        record = dict(schema=1, status="unsigned development rehearsal", source=info,
                      source_index=expected, host=data["host"], kit_id=data["id"],
                      compiler=data["compiler"], manifest=digest, packages=kit.inventory(packages),
                      components={name: kit.digest(staged / name) for name in
                                  (kit.CLI, kit.RUNTIME, "Cargo.lock", "notices/DEPENDENCIES.txt")},
                      guide={k: v for k, v in data["files"].items() if k.startswith("guide/")},
                      docs_requirements=kit.digest(source / "docs-requirements.txt"),
                      system=platform.freedesktop_os_release()["PRETTY_NAME"],
                      python=platform.python_version(),
                      tools={tool: capture(tool, "--version", cwd=source).decode().splitlines()[0]
                             for tool in ["rustc", "cargo", "cc", "clang-18", "dpkg-deb", "tar"]})
        write(packages / "candidate.json", record)
        packages.rename(out)
    print(kit.digest(out / "candidate.json"), "candidate.json")


def verify(root, expected):
    record = root / "candidate.json"
    require(not record.is_symlink() and kit.digest(record) == expected, "Untrusted record")
    data = json.loads(record.read_bytes())
    require(data["schema"] == 1 and data["host"] == kit.HOST, "Schema or host mismatch")
    require({p.name for p in root.iterdir()} == set(data["packages"]) | {record.name},
            "Unexpected or missing artifact")
    for name, digest in data["packages"].items():
        path = root / name
        require(path.is_file() and not path.is_symlink() and kit.digest(path) == digest, name)
    archive, = root.glob("*.tar.gz")
    deb, = root.glob("*.deb")
    with tempfile.TemporaryDirectory() as d:
        base = Path(d)
        with tarfile.open(archive) as package:
            require(all(item.isfile() or item.isdir() for item in package), "Invalid kit member")
            package.extractall(base, filter="data")
        subprocess.run(["dpkg-deb", "--extract", deb, base / "system"], check=True, timeout=120)
        for parent in [base, base / "system/opt"]:
            folder = parent / ("jaba-" + data["kit_id"])
            info = kit.verify(folder, data["manifest"])
            require(info["revision"] == data["source"]["revision"], "Revision mismatch")
            for name, digest in (data["components"] | data["guide"]).items():
                require(info["files"][name] == digest, name)
    print("Verified both packages and matching kit inventories", data["kit_id"])


class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []

    def handle_starttag(self, tag, attrs):
        for key, value in attrs:
            if key in {"href", "src"} and value:
                self.links.append(value)


def restore(dest):
    info = export(PAGES, dest)
    count = 0
    for page in dest.rglob("*.html"):
        links = Links()
        links.feed(page.read_text(encoding="utf-8"))
        for link in links.links:
            u = urlsplit(link)
            if u.scheme or u.netloc or not u.path:
                continue
            path = (page.parent / unquote(u.path)).resolve()
            if path.is_dir():
                path /= "index.html"
            require(path.is_relative_to(dest.resolve()) and path.is_file(), f"{page.name} {link}")
            count += 1
    downloads = dest / "downloads"
    require(len(list(downloads.glob("*.sha256"))) == 2, "Expected two legacy checksums")
    for checksum in downloads.glob("*.sha256"):
        archive = checksum.with_suffix("")
        require(checksum.read_text().strip() == kit.digest(archive) + "  " + archive.name,
                "Archived checksum mismatch")
    require(kit.digest(downloads / "jaba-0.6.0-linux-x86_64.tar.gz") == LEGACY,
            "Wrong v0.6 archive")
    print(info, len(kit.inventory(dest)), "files,", count, "local links restored")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ["prepare", "assemble", "verify", "restore"]:
        command = commands.add_parser(name)
        command.add_argument("directory", type=Path)
        if name == "prepare":
            command.add_argument("--revision", required=True)
        if name in {"assemble", "verify"}:
            command.add_argument("--sha256", required=True)
    args = parser.parse_args()
    if args.command == "prepare":
        prepare(args.revision, args.directory)
    elif args.command == "restore":
        restore(args.directory)
    elif args.command == "assemble":
        assemble(args.directory, args.sha256)
    else:
        verify(args.directory, args.sha256)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"Candidate check failed — {error}")
