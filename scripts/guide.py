"""Embed search data for file:// readers without a server."""
import json
from pathlib import Path


def on_post_build(config):
    pages = [[p.with_suffix(".html").name, p.read_text().splitlines()[0][2:], p.read_text()]
             for p in sorted(Path(config.docs_dir).glob("*.md"))]
    Path(config.site_dir, "index-data.js").write_text("window.guide = " + json.dumps(pages) + ";")


def on_page_content(html, page, **kwargs):
    if page.file.src_path != "library.md":
        return html
    import sys
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from catalog_matrix import catalog, markup

    from library_cases import lessons
    from html import escape

    samples = []
    for name, text, expected in lessons():
        result = "\n".join(value for _, value in expected)
        samples.append(f'<details><summary>{name} · Source and output</summary>'
                       f'<pre><code>{escape(text)}</code></pre>'
                       f'<p>Expected output</p><pre><code>{escape(result)}</code></pre></details>')
    return html.replace("<!-- projects -->", "".join(samples)) + markup(catalog(), offline=True)
