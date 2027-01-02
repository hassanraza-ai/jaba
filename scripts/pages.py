"""Stage the hosted guide. Preserve existing downloads when deploying to gh-pages."""

import argparse
import hashlib
from practice_offline import verify
import re
from pathlib import Path
from shutil import copyfile

from download_page import render

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--guide-only", action="store_true",
                    help="Stage just the guide, leaving playground and downloads untouched")
args = parser.parse_args()
site = Path("dist/site")
pages = Path("dist/pages")
if not args.guide_only:
    bundle_root = Path("dist/playground")
    worker = bundle_root / "sw.js"
    hashes = verify(bundle_root)
    for page in site.iterdir():
        if page.suffix in {".js", ".css", ".html"} and hashes.get("guide/" + page.name) != hashlib.sha256(page.read_bytes()).hexdigest():
            raise ValueError(f"Guide differs from practice at {page.name}. Rebuild both.")
    required = {"jaba.wasm", "bundle.js", "index.html", "notices.txt", "catalog.html",
                "catalog.json", "course/index.html", "course/course.css"}
    if not required.issubset(hashes) or not any(n.endswith(".zip") for n in hashes):
        raise ValueError("Missing practice or workbook files")
    if {n[6:] for n in hashes if n.startswith("guide/")} != {
            p.name for p in site.iterdir() if p.suffix in {".js", ".css", ".html"}}:
        raise ValueError("Guide file set differs from practice")
pages.mkdir(exist_ok=True, parents=True)
archive = "jaba-0.6.0-linux-x86_64.tar.gz"
repo = "https://github.com/hassanraza-ai/jaba"
links = {
    "beta": [("install.html", "Get beta packages"),
             ("playground/course/", "Open the workbook")],
    "index": [("playground/#salam", "Write your first program →"),
              ("playground/#score", "Try the score puzzle")],
    "learn": [("playground/#score", "Run the score example →"),
              ("playground/#marks", "Explore a list")],
    "input": [("playground/#blank", "Type in a blank program →")],
    "status": [(f"{repo}/blob/main/LICENSING.md", "Licensing your programs"),
               (f"{repo}/tree/main/examples/shop", "Explore the shop"),
               (f"{repo}/tree/main/examples/roster", "Open the register"),
               (f"{repo}/blob/main/plan/quality/README.md", "Review the roadmap")],
    "performance": [(f"{repo}/blob/main/plan/quality/optimization.md", "See all eight paired runs"),
                    (f"{repo}/blob/main/plan/quality/payload-host.json", "View raw samples")],
    "development": [(repo, "Browse the source"),
                    (f"{repo}/tree/v0.6.0", "View the release tag")],
}
for source in site.iterdir():
    if source.suffix in (".js", ".css"):
        copyfile(source, pages / source.name)
    if source.suffix != ".html":
        continue
    html = source.read_text(encoding="utf-8").replace(
        "Offline guide", f'<a href="{repo}">GitHub</a>'
    )
    html = html.replace("</nav>", '<a href="install.html">Install</a><a href="playground/">Practice · تمرين</a></nav>')
    if source.stem in links:
        actions = "".join(f'<a href="{url}">{label}</a>' for url, label in links[source.stem])
        html = html.replace("</h1>", f'</h1>\n<p class="actions">{actions}</p>', 1)
    if source.name == "index.html":
        html = html.replace(
            "Download the Linux archive and its SHA-256 file from the Jaba website. "
            "If you already extracted this guide with the compiler, use the matching bin directory.",
            f'<a href="downloads/{archive}" download>Download Jaba v0.6.0 for Linux x86-64</a> · '
            f'<a href="downloads/{archive}.sha256" download>SHA-256 file</a></p>\n'
            "<p>Save both files in one directory.",
        )
        assert "downloads/" in html and "playground/#salam" in html
    assert 'href="playground/"' in html
    (pages / source.name).write_text(html, encoding="utf-8")

assert (pages / "index.html").is_file()
(pages / "install.html").write_text(render((pages / "beta.html").read_text(encoding="utf-8")), encoding="utf-8")
if not args.guide_only:
    practice = pages / "playground"
    practice.mkdir(exist_ok=True)
    # Stage only the offline worker’s explicit asset list. Include nested
    # workbook ZIPs, the library catalog and the worker that verifies them.
    for asset, digest in hashes.items():
        if not re.fullmatch(r"((course|guide)/)?[A-Za-z0-9_-]+[.][A-Za-z0-9]+", asset):
            raise ValueError(f"Unexpected practice file {asset}")
        if hashlib.sha256((bundle_root / asset).read_bytes()).hexdigest() != digest:
            raise ValueError(f"Rebuild the practice asset {asset}")
        (practice / asset).parent.mkdir(exist_ok=True)
        copyfile(bundle_root / asset, practice / asset)
    copyfile(worker, practice / "sw.js")
