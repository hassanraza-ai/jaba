"""Embed search data for file:// readers without a server."""
import json
from pathlib import Path


def on_post_build(config):
    pages = [[p.with_suffix(".html").name, p.read_text().splitlines()[0][2:], p.read_text()]
             for p in sorted(Path(config.docs_dir).glob("*.md"))]
    Path(config.site_dir, "index-data.js").write_text("window.guide = " + json.dumps(pages) + ";")
