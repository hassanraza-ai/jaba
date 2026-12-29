"""Collect upstream license texts for the actual locked Linux dependency graph."""
import json
from pathlib import Path
import shutil
import subprocess as sp
import sys


def output(*args):
    return sp.check_output(args, text=True).strip()


dest = Path(sys.argv[1])
dest.mkdir(parents=True)
rust = Path(output("rustc", "--print", "sysroot")) / "share/doc/rust"
shutil.copytree(rust / "licenses", dest / "rust")
shutil.copy(rust / "COPYRIGHT-library.html", dest / "rust")
flags = ["--locked", "--offline"]
packages = json.loads(output("cargo", "metadata", "--format-version=1", *flags))["packages"]
used = output("cargo", "tree", "--workspace", "--prefix", "none", *flags).splitlines()
rows = []
for package in packages:
    name = package["name"]
    version = package["version"]
    if not package["source"] or f"{name} v{version}" not in used:
        continue
    root = Path(package["manifest_path"]).parent
    folder = dest / f"{name}-{version}"
    folder.mkdir()
    for file in root.iterdir():
        if file.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT")):
            if file.is_file():
                shutil.copy(file, folder)
            else:
                shutil.copytree(file, folder / file.name)
    if not list(folder.iterdir()) or not package["license"]:
        raise SystemExit(f"Review license for {name}")
    rows.append(f'{name} {version}   {package["license"]}')
print("Collected notices for", len(rows), "Rust dependencies")
(dest / "DEPENDENCIES.txt").write_text("\n".join(sorted(rows)) + "\n")
