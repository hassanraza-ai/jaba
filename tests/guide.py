"""Check every executable lesson, expected output and local guide link."""
import html
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile

cli = Path(sys.argv[1]).resolve()
site = Path(sys.argv[2])
expected = {"index": ["سلام دنيا"], "errors": ["حسن"],
            "learn": ["حسن — 16", "حسن — 18", "3\n2\n39", "35", "حسن\nحسن", "ودرېږه\nپام کوه\nځه", "7\nحسن — 18\nغيرحاضر", "0", "37.5\n0.3\n5.36\n2.34\n-2", "حسن\nعمر\nعمر\nحسن","سلام حسن\nسلام عمر","12\n15\n12\n15\nسلام عمر"]}
count = 0
pages = list(site.glob("*.html"))
assert len(pages) == 6
with tempfile.TemporaryDirectory() as tmp:
    src = Path(tmp) / "lesson.jaba"
    for page in pages:
        raw = page.read_text()
        for url in re.findall(r'(?:href|src)="([^"]+)"', raw):
            assert (site / url.split("#")[0]).is_file(), (page, url)
        snippets = re.findall(r'<code class="language-jaba">(.*?)</code>', raw, re.S)
        assert len(snippets) == len(expected.get(page.stem, [])), page
        for i, snippet in enumerate(snippets):
            src.write_text(html.unescape(snippet))
            out = sp.check_output([cli, "wachalawa", src], text=True, timeout=20)
            assert out == expected[page.stem][i] + "\n", (page, out)
            count += 1
    src.write_text('نوم = "حسن"\nوليکه(نام)')
    r = sp.run([cli, "wagora", src], capture_output=True, text=True, timeout=5)
    assert r.returncode == 1 and "J1001" in r.stderr and "وليکه(نوم)" in r.stderr
for path in [Path("PLAN.md"), *Path("plan").glob("*.md"), Path("README.md")]:
    for url in re.findall(r'\]\(([^ )#]+)', path.read_text()):
        if "://" not in url:
            assert (path.parent / url).exists(), (path, url)
print(len(pages), "offline pages,", count, "runnable lessons, typo and links passed")
