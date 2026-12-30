"""Stage the public guide and practice site. Keep release downloads on gh-pages."""

from pathlib import Path
from shutil import copyfile

site = Path("dist/site")
pages = Path("dist/pages")
practice = pages / "playground"
practice.mkdir(exist_ok=True, parents=True)
archive = "jaba-0.6.0-linux-x86_64.tar.gz"
repo = "https://github.com/hassanraza-ai/jaba"
for source in site.iterdir():
    if source.suffix in (".js", ".css"):
        copyfile(source, pages / source.name)
    if source.suffix != ".html":
        continue
    html = source.read_text(encoding="utf-8").replace(
        "Offline guide", f'<a href="{repo}">GitHub</a>'
    )
    html = html.replace("</nav>", '<a href="playground/">Practice · تمرين</a></nav>')
    if source.name == "index.html":
        html = html.replace(
            "Download the Linux archive and its SHA-256 file from the Jaba v0.6.0 release on GitHub.",
            f'<a href="downloads/{archive}" download>Download Jaba v0.6.0 for Linux x86-64</a> · '
            f'<a href="downloads/{archive}.sha256" download>SHA-256 file</a></p>\n'
            "<p>Save both files in one directory.",
        ).replace(
            "</h1>",
            '</h1>\n<p><strong><a href="playground/#salam">Write your first program in the browser →</a></strong> '
            "Try 15 exercises or start a blank program. No installation required.</p>",
            1,
        )
        assert "downloads/" in html and "playground/#salam" in html
    assert 'href="playground/"' in html
    (pages / source.name).write_text(html, encoding="utf-8")

assert (pages / "index.html").is_file()
for asset in (
    "index.html",
    "style.css",
    "worker.js",
    "bundle.js",
    "jaba.wasm",
    "examples.json",
    "words.txt",
    "notices.txt",
):
    copyfile(Path("dist/playground") / asset, practice / asset)
