"""Stage and verify a private, offline teaching folder from prebuilt components."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import sys
import tempfile

sys.dont_write_bytecode = True
import kit

RECORD = "classroom.json"


def require(ok, message):
    if not ok:
        raise ValueError(message)


def files(root):
    require(root.is_dir() and not root.is_symlink(), "Expected a real directory")
    result = {}
    for item in sorted(root.rglob("*")):
        rel = item.relative_to(root).as_posix()
        require(not item.is_symlink(), f"Unexpected link {rel}")
        if item.is_dir():
            continue
        require(item.is_file(), f"Unexpected file type {rel}")
        result[rel] = kit.digest(item)
    return result


def components(native, editors, practice, digest):
    info = kit.verify(native, digest)
    inventory = files(editors)
    require("SHA256SUMS" in inventory, "Missing adapter inventory")
    del inventory["SHA256SUMS"]
    expected = "".join(f"{value}  {name}\n" for name, value in inventory.items())
    require((editors / "SHA256SUMS").read_text(encoding="utf-8") == expected, "Editor digest mismatch")
    meta = json.loads((editors / "bundle.json").read_bytes())
    require(meta["private"] is True and meta["revision"] == info["revision"], "Wrong editor revision")
    require(meta["vsix"] in inventory and meta["vsix"].endswith(".vsix"), "Missing VSIX")
    assets = files(practice)
    require("sw.js" in assets, "Missing practice worker")
    del assets["sw.js"]
    line = (practice / "sw.js").read_text(encoding="utf-8").splitlines()[0]
    prefix, marker, content = line.partition(", files = ")
    require(marker and prefix.startswith('const version = "'), "Unexpected practice manifest")
    require(json.loads(content.removesuffix(";")) == assets, "Practice inventory mismatch")
    require({"jaba.wasm", "catalog.html", "index.html", "course/index.html"} <= assets.keys()
            and len([k for k in assets if k.endswith(".zip")]) == 26, "Incomplete practice site")
    return info


def inventory(folder, info, mapping):
    notices = {"kit": "kit/notices/DEPENDENCIES.txt",
               "adapters": "adapters/bundle.json", "practice": "practice/notices.txt"}
    parts = {}
    for group, notice in notices.items():
        require(notice in mapping, "Missing third-party notices for " + group)
        items = {path: sha for path, sha in mapping.items() if path.startswith(group + "/")}
        size = sum((folder / path).stat().st_size for path in items)
        index = json.dumps(items, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()
        parts[group] = dict(files=len(items), bytes=size, index_sha256=hashlib.sha256(index).hexdigest(),
                            notice=notice, notice_sha256=mapping[notice])
    system = info["host"].split("-")[0]
    sdk = {"windows": "x64 MSVC, Windows SDK and LLVM Clang",
           "macos": "Xcode Command Line Tools",
           "linux": "Ubuntu 24.04 x86-64 with clang-18 and build-essential"}[system]
    return dict(schema=1, host=info["host"], revision=info["revision"], components=parts,
                project_license="Apache-2.0", redistribution_approved=False,
                updates="Replace with a separately verified matching set. Retain the previous folder.",
                provision_separately=[sdk, "Python 3.11+ for management and local practice server",
                                      "Tk for the optional source manager", "fonts and editors",
                                      "optional OS, database, media and device providers"])


def verify(folder, expected):
    record = folder / RECORD
    require(not record.is_symlink() and kit.digest(record) == expected, "Wrong classroom digest")
    mapping = files(folder)
    del mapping[RECORD]
    data = json.loads(record.read_bytes())
    require(data["schema"] == 1 and data["private"] is True and mapping == data["files"],
            "Classroom contents changed")
    info = components(folder / "kit", folder / "adapters", folder / "practice",
                      mapping["kit/jaba-kit.json"])
    require(info["host"] == data["host"] and info["revision"] == data["revision"],
            "Unexpected kit identity")
    if "COMPONENTS.json" in mapping:
        declared = json.loads((folder / "COMPONENTS.json").read_bytes())
        require(declared == inventory(folder, info, mapping), "Mismatched component inventory")
    return data


def stage(native, editors, practice, digest, dest):
    require(not dest.exists() and not dest.is_symlink(), "Choose an unused destination")
    for src in (native, editors, practice):
        require(not dest.resolve().is_relative_to(src.resolve()), "Keep output outside the input")
    info = components(native, editors, practice, digest)
    if kit.SYSTEM == "windows":
        tools = "Clang, Visual Studio C++ and the Windows SDK in an x64 developer shell"
    elif kit.SYSTEM == "macos":
        tools = "Xcode Command Line Tools"
    else:
        tools = "Ubuntu 24.04 x86-64, Clang 18 and build-essential"
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        folder = Path(tmp) / "classroom"
        folder.mkdir()
        for src, name in ((native, "kit"), (editors, "adapters"), (practice, "practice")):
            shutil.copytree(src, folder / name, symlinks=True)
        (folder / "START.html").write_text(f"""<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Jaba classroom · ژبه</title>
<style>body{{max-width:46rem;margin:auto;padding:1rem;color:#153e39;background:#fbfaf6;font:1.1rem/1.7 system-ui}}a{{color:#125548}}code{{overflow-wrap:anywhere}}p[lang]{{font-size:1.4rem}}</style>
<h1>Jaba classroom · ژبه</h1>
<p lang="ps" dir="rtl">لومړے سبق پرانيزئ. خپل پروګرام په خپل فولډر کښې وساتئ.</p>
<p>Private preview · {info['host']} · {info['revision'][:12]}</p>
<p>Check <a href="COMPONENTS.json">component sizes, prerequisites and notice locations</a> before sharing. This preview is private.</p>
<h2>1. Open the <a href="kit/guide/index.html">offline guide</a></h2>
<p>Use a separate folder for each learner. Keep the original kit and adapter files together and read-only.</p>
<h2>2. Try the browser exercises</h2>
<p>From this folder start a local practice server with Python 3. Use <code>py -3</code> on Windows.</p>
<code>python3 -m http.server 8765 --bind 127.0.0.1 --directory practice</code>
<p>Open <a href="http://127.0.0.1:8765/">practice</a> or the
<a href="http://127.0.0.1:8765/course/">workbook</a> on this computer. Stop with Ctrl+C.</p>
<h2>3. Run a native program</h2>
<p>Prepare {tools} before going offline. These tools are separate. From the kit folder run
<code>./bin/jaba halat --native</code> and <code>./bin/jaba wachalawa examples/score.jaba</code>.
In PowerShell use <code>.\\bin\\jaba.exe</code>. Expect <bdi>حسن — 18</bdi>.</p>
<p>Choose an editor in <code>adapters/editors/README.md</code>. Use only trusted projects and packages.
No account, public connection or editor extension is required for the native example.</p></html>""", encoding="utf-8")
        contents = files(folder)
        report = folder / "COMPONENTS.json"
        report.write_text(json.dumps(inventory(folder, info, contents), indent=2, sort_keys=True)
                          + "\n", encoding="utf-8")
        contents[report.name] = kit.digest(report)
        record = dict(schema=1, private=True, revision=info["revision"], host=info["host"], files=contents)
        index = folder / RECORD
        index.write_text(json.dumps(record, sort_keys=True, indent=2, ensure_ascii=False)+"\n", encoding="utf-8")
        sha = kit.digest(index)
        verify(folder, sha)
        folder.rename(dest)
        return sha


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    actions = parser.add_subparsers(dest="action", required=True)
    build = actions.add_parser("stage")
    for name in ("kit", "editors", "practice", "output"):
        build.add_argument(name, type=Path)
    build.add_argument("--sha256", required=True, help="Trusted kit manifest SHA-256")
    check = actions.add_parser("verify")
    check.add_argument("output", type=Path)
    check.add_argument("--sha256", required=True, help="Trusted classroom.json SHA-256")
    args = parser.parse_args()
    try:
        if args.action == "stage":
            print(stage(args.kit, args.editors, args.practice, args.sha256, args.output))
        else:
            print("Verified", len(verify(args.output, args.sha256)["files"]), "files")
    except (OSError, ValueError, TypeError, KeyError, IndexError) as exc:
        sys.exit(f"غلطي — {exc}")
