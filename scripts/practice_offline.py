"""Write a worker for the exact practice bundle, including the offline workbook."""

import hashlib
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "course"))
from lessons import lessons


def digest(data):
    return hashlib.sha256(data).hexdigest()


def bundle(site):
    template = (ROOT / "playground/service-worker.js").read_bytes()
    names = [
        "index.html", "bundle.js", "style.css", "worker.js", "jaba.wasm",
        "examples.json", "words.txt", "notices.txt", "catalog.html", "catalog.json",
        "course/index.html", "course/course.css",
    ]
    names += sorted(f"course/{lesson.key}-{kind}.zip" for lesson in lessons for kind in ("start", "solution"))
    if not all(re.fullmatch(r"(course/)?[a-zA-Z0-9_-]+[.][a-zA-Z0-9]+", n) for n in names):
        raise ValueError("Check workbook assets")
    names.extend(sorted(f"guide/{p.stem}.html" for p in (ROOT / "docs").glob("*.md")))
    names.extend(["guide/index-data.js", "guide/guide.css", "guide/guide.js"])
    missing = [name for name in names if not (site / name).is_file()]
    if missing:
        raise ValueError(f"Missing practice assets {missing}. Run scripts/playground.sh")
    index = site / "index.html"
    original = re.sub(rb' data-practice="[a-f0-9]{64}"', b"", index.read_bytes(), count=1)
    if original.count(b"<html ") != 1:
        raise ValueError("Expected the practice HTML root")
    hashes = {n: digest(original if n == "index.html" else (site / n).read_bytes()) for n in names}
    version = digest(template + json.dumps(hashes, sort_keys=True).encode())
    stamped = original.replace(b"<html ", f'<html data-practice="{version}" '.encode(), 1)
    hashes["index.html"] = digest(stamped)
    header = "const version = " + json.dumps(version) + ", files = " + json.dumps(hashes) + ";\n"
    return version, hashes, stamped, header.encode() + template


def verify(site):
    version, hashes, stamped, worker = bundle(site)
    if (site / "sw.js").read_bytes() != worker or (site / "index.html").read_bytes() != stamped:
        raise ValueError("Mixed practice build. Rebuild with scripts/playground.sh")
    return hashes


def generate(site):
    version, hashes, stamped, worker = bundle(site)
    (site / "index.html").write_bytes(stamped)
    (site / "sw.js").write_bytes(worker)
    print(len(hashes), "offline practice assets", version[:12])
    return version


if __name__ == "__main__":
    generate(Path("dist/playground"))
