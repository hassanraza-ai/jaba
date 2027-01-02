"""Check every executable lesson, expected output and local guide link."""
import html
import json
import math
import statistics
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile

from first_session import check_guide

cli = Path(sys.argv[1]).resolve()
site = Path(sys.argv[2])
expected = {"status": ["دومره مال نشته"], "index": ["سلام دنيا"], "errors": ["حسن"],
            "learn": ["حسن — 16", "حسن — 18", "3\n2\n39", "35", "حسن\nحسن", "ودرېږه\nپام کوه\nځه", "7\nحسن — 18\nغيرحاضر", "0", "37.5\n0.3\n5.36\n2.34\n-2", "حسن\nعمر\nعمر\nحسن","سلام حسن\nسلام عمر","12\n15\n12\n15\nسلام عمر"]}
count = 0
check_guide(site)
sys.path.insert(0, str(Path("scripts").resolve()))
from catalog_matrix import catalog, markup
from library_cases import lessons

library = (site / "library.html").read_text()
assert markup(catalog(), offline=True) in library, "Guide catalog drift"
for _, source, _ in lessons():
    assert html.escape(source) in library
# The published walkthrough, the exercise and the native example should agree.
readme = Path("README.md").read_text()
score = Path("examples/score.jaba").read_text().split("\n", 1)[1]
assert f"```text\n{score}```" in readme
assert score in Path("docs/learn.md").read_text()

# Guard the two public benchmark tables against transcription errors.
languages = json.loads(Path("plan/quality/payload-host.json").read_text())["languages"]
performance = Path("docs/performance.md").read_text()
for key, title in [("integer", "Integer loop"), ("text", "Unicode text"), ("array", "Array"),
                   ("parse", "Parse file"), ("tasks", "Four tasks"), ("school", "School report")]:
    medians, pairs = [], []
    for name in ("C", "Rust", "Go", "Python", "Jaba"):
        values = sorted(languages[name]["request_us"][key])
        assert len(values) == 30
        median = f"{statistics.median(values):.2f}"
        medians.append(median)
        pairs.append(f"{median} / {values[math.ceil(.95 * len(values)) - 1]:.2f}")
    for text, row in [(readme, medians), (performance, [pairs[-1], *pairs[:-1]])]:
        assert "| " + " | ".join([title, *row]) + " |" in text.replace("**", ""), title

pages = list(site.glob("*.html"))
assert {p.stem for p in pages} == {"index", "input", "learn", "errors", "reference", "development",
                                   "interop", "status", "performance", "beta", "library"}
with tempfile.TemporaryDirectory() as tmp:
    # The catalog introduction uses an import, which requires a project.
    project = Path(tmp) / "school"
    (project / "src").mkdir(parents=True)
    (project / "jaba.toml").write_bytes(Path("examples/marksheet/jaba.toml").read_bytes())
    sample, = re.findall(r'<code class="language-text">(.*?)</code>', library, re.S)
    for marks, want in [("[۰، ۷۰، ۸۰]", "50.0"), ("[]", "لړۍ تشه ده")]:
        text = html.unescape(sample).replace("[۰، ۷۰، ۸۰]", marks)
        (project / "src/main.jaba").write_text(text, encoding="utf-8")
        out = sp.check_output([cli, "wachalawa"], cwd=project, text=True, timeout=20)
        assert out == want + "\n", (marks, out)
    print("Catalog walkthrough passed for a full and an empty class")
    src = Path(tmp) / "lesson.jaba"
    for page in pages:
        raw = page.read_text()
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
