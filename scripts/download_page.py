"""Build the hosted installer chooser. No remote lookups during guide builds."""
import json
from pathlib import Path
import re

TAG = "v0.12.0-beta.2"
FOLDER = f"downloads/{TAG}/"
PACKAGES = {
    "windows": ("Windows x64", "Use Clang, Visual Studio C++ tools and the Windows SDK.",
                [("Windows setup", "windows-x86_64-setup.exe"), ("Portable ZIP", "windows-x86_64.zip")]),
    "ubuntu": ("Ubuntu 24.04 x86-64", "The .deb requests Clang 18 and build-essential via apt. Install both first for the archive.",
               [("Debian package", "linux-x86_64.deb"), ("Portable tar.gz", "linux-x86_64.tar.gz")]),
    "apple": ("Mac · Apple Silicon", "For M-series chips. Install Xcode Command Line Tools.",
              [("Apple Silicon installer", "macos-aarch64.pkg")]),
    "intel": ("Mac · Intel", "For Intel processors. Install Xcode Command Line Tools.",
              [("Intel installer", "macos-x86_64.pkg")]),
}


def render(beta):
    records = json.loads(Path(__file__).with_name("beta-downloads.json").read_text())
    cards = []
    for system, (title, hint, choices) in PACKAGES.items():
        items = []
        for label, suffix in choices:
            name = f"jaba-{TAG[1:]}-{suffix}"
            data = records.pop(name)
            digest = data["sha256"]
            assert re.fullmatch("[0-9a-f]{64}", digest) and data["bytes"] > 0
            items.append(f'''<div class="file"><a download href="{FOLDER}{name}">{label}
<span>{data["bytes"] / 1_000_000:.1f} MB ↓</span></a>
<details><summary>SHA-256 · {label}</summary><code>{digest}</code></details></div>''')
        cards.append(f'''<section id="{system}"><h2>{title}</h2><p>{hint}</p>{"".join(items)}</section>''')
    assert not records
    header, content = beta.split('<main data-guide="beta">', 1)
    header = header.replace("<title>Beta", "<title>Install").replace(' aria-current="page"', '')
    header = header.replace('href="install.html"', 'href="install.html" aria-current="page"')
    footer = content.split("</main>", 1)[1]
    body = Path(__file__).with_name("install.html").read_text(encoding="utf-8")
    return header + body.replace("{{cards}}", "\n".join(cards)).replace("{{tag}}", TAG) + footer
