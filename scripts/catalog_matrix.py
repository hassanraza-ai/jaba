"""Build the static capability table. Missing fixtures fail browser CI."""
import html
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from library_contracts import enrich

SOURCE = Path("crates/catalog/src/lib.rs").read_text().split("\ncatalog! {", 1)[1].split("\n}", 1)[0]
ENTRY = re.compile(r'(\w+) "([^"]+)" "([^"]+)" "([^"]+)" \[([^\]]*)\] (.+);')
NATIVE = {
    "انځور هندسه": "Host graphics and geometry backend",
    "غږ کړکۍ": "Host audio or window backend",
    "ریکارډ": "Native process diagnostics",
    "شبکه URL HTTP WebSocket": "Host networking and URL backend",
    "ډېټابېس SQL": "Native SQLite database",
}
LIMITS = {
    "Property TempDir EndTemp Freeze Tick Restore": "Native test runner and thread fixtures",
    "TarList TarRead FileTemp FileWatch Directory PathRoot FileReplace FileChunk": "Host filesystem",
    "Now Elapsed": "Host clocks",
    "Env Process Exit Stderr": "Process environment and control",
}
VIRTUAL = {
    "FileRead FileWrite FileAppend FileSize FileList FileRemove": "Temporary flat files per run",
    "Platform": "Reports browser-wasm32",
    "Args": "No command arguments",
    "Prompt": "Reads supplied input lines",
}


def catalog():
    entries = []
    for line in SOURCE.strip().splitlines():
        match = ENTRY.fullmatch(line.strip())
        if not match:
            raise ValueError(line)
        op, module, name, roman, args, result = match.groups()
        reason = next((s for key, s in NATIVE.items() if module in key.split()), None)
        reason = next((s for key, s in LIMITS.items() if op in key.split()), reason)
        virtual = next((s for key, s in VIRTUAL.items() if op in key.split()), None)
        entries.append(dict(id=len(entries), operation=op, module=module, name=name, roman=roman,
                            arguments=args.split(",") if args else [], result=result,
                            capability="native" if reason else "virtual" if virtual else "shared",
                            note=reason or virtual or "In-memory operation"))
    assert len({item["operation"] for item in entries}) == len(entries)
    enrich(entries)
    return {"schema": 1, "milestone": "P5", "entries": entries}


def dictionary(entries):
    words = Path("crates/input/src/words.txt").read_text().splitlines()
    words.extend(e["roman"] + " " + e["name"] for e in entries)
    return "\n".join(dict.fromkeys(words)) + "\n"


def markup(data, offline=False):
    labels = {"shared": "Shared · دواړه", "native": "Native · کمپيوټر", "virtual": "Virtual · تمرين"}
    rows = []
    for item in data["entries"]:
        e = {k: html.escape(v) for k, v in item.items() if isinstance(v, str)}
        tag = e["operation"]
        hosts = html.escape(", ".join(item["hosts"]))
        source = (f'<small>Test source · {e["fixture"]}</small>' if offline else
                  f'<a href="https://github.com/hassanraza-ai/jaba/blob/main/{e["fixture"]}">Test source ↗</a>')
        rows.append(f'''<article id="op-{tag}" data-mode="{e['capability']}" data-status="{e['status']}">
<div class="lib-head"><bdi dir="rtl">{e['module']}.{e['name']}</bdi>
<span>{labels[e['capability']]} · {e['status']}</span></div>
<code dir="ltr">{e['romanCall']}</code>
<p><bdi dir="rtl">{e['signature']}</bdi></p>
<p>{e['purpose']}</p>
<details id="case-{tag}"><summary>Examples and contract · بېلګې</summary>
<div class="lib-example"><bdi dir="rtl">{e['example']}</bdi></div>
<p>Boundary · <bdi dir="rtl">{e['boundary']}</bdi></p>
<p>{e['effects']}</p>
<p>{e['ownership']} {e['errors']}</p>
<p dir="rtl">{e['practicePs']}</p>
<p>{e['note']}</p>
<p><strong>Verified hosts</strong> {hosts}</p>
<p><strong>Requires</strong> {e['dependencies']}</p>
{source}
</details></article>''')
    template = Path("scripts/catalog.html").read_text(encoding="utf-8")
    return template.replace("<!-- operations -->", "\n".join(rows))


if __name__ == "__main__":
    data = catalog()
    dest = Path("dist/playground")
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "catalog.json").write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")
    (dest / "words.txt").write_text(dictionary(data["entries"]))
    (dest / "catalog.html").write_text('''<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>کتابتون · Jaba</title>
<style>body{font:1rem/1.6 system-ui,sans-serif;margin:auto;padding:1rem;max-width:65rem;color:#183742}
a{color:#036861}header{display:flex;justify-content:space-between}</style>
<header><a href="./">← Practice · تمرين</a><a href="catalog.json">JSON inventory</a></header>
<main><h1>Library · کتابتون</h1>
<p>Start a project with <bdi>راوړه ليک</bdi> and try <bdi>وليکه(ليک.پښتو_شمېرې("42"))</bdi>.
Select each Roman hint explicitly. The compiler reads the saved Pashto spelling.</p>'''
        + markup(data) + "</main></html>\n")
