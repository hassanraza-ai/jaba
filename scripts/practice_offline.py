"""Write a worker for the exact practice bundle, including the offline workbook."""

import hashlib
import json
from pathlib import Path
import re


def digest(data):
    return hashlib.sha256(data).hexdigest()


def generate(site):
    template = (Path(__file__).resolve().parents[1] / "playground/service-worker.js").read_bytes()
    names = [
        "index.html", "bundle.js", "style.css", "worker.js", "jaba.wasm",
        "examples.json", "words.txt", "notices.txt", "catalog.html", "catalog.json",
        "course/index.html", "course/course.css",
    ]
    names += sorted("course/" + p.name for p in (site / "course").glob("*.zip"))
    if len(names) == 12 or not all(re.fullmatch(r"[a-zA-Z0-9_./-]+", n) for n in names):
        raise ValueError("Check workbook assets")
    index = site / "index.html"
    original = re.sub(rb' data-practice="[a-f0-9]{64}"', b"", index.read_bytes(), count=1)
    if original.count(b"<html ") != 1:
        raise ValueError("Expected the practice HTML root")
    hashes = {n: digest(original if n == "index.html" else (site / n).read_bytes()) for n in names}
    version = digest(template + json.dumps(hashes, sort_keys=True).encode())
    stamped = original.replace(b"<html ", f'<html data-practice="{version}" '.encode(), 1)
    index.write_bytes(stamped)
    hashes["index.html"] = digest(stamped)
    header = "const version = " + json.dumps(version) + ", files = " + json.dumps(hashes) + ";\n"
    (site / "sw.js").write_bytes(header.encode() + template)
    print(len(names), "offline practice assets", version[:12])
    return version


if __name__ == "__main__":
    generate(Path("dist/playground"))
