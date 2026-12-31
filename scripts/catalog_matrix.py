"""Build the static capability table. Missing fixtures fail browser CI."""
import html
import json
from pathlib import Path
import re

SOURCE = Path("crates/catalog/src/lib.rs").read_text().split("\ncatalog! {", 1)[1].split("\n}", 1)[0]
ENTRY = re.compile(r'(\w+) "([^"]+)" "([^"]+)" "([^"]+)" \[([^\]]*)\] (.+);')
NATIVE = {
    "انځور هندسه": "Native graphics engine and host fonts",
    "غږ کړکۍ": "Native media or desktop device provider",
    "ریکارډ": "Native process diagnostics",
    "شبکه URL HTTP WebSocket": "Native networking library",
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
    return {"schema": 1, "milestone": "0.11-dev", "entries": entries}


if __name__ == "__main__":
    data = catalog()
    dest = Path("dist/playground")
    (dest / "catalog.json").write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")
    parts = ['''<!doctype html><html lang="ps" dir="rtl"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>کتابتون · Jaba</title>
<style>
body{font:1.08rem/1.8 system-ui,sans-serif;margin:auto;padding:1rem;max-width:68rem;color:#163442}
table{border-collapse:collapse;width:100%}td,th{border-bottom:1px solid #cfdee1;padding:.55rem;text-align:start}
th{background:#e9f4f2}td:last-child{font-size:.9rem}div{overflow:auto}a{color:#005e64}
</style><a href="./">تمرين ته واپس</a><h1>کتابتون</h1>
<p dir="ltr" lang="en">0.11-dev · Search with Ctrl+F or ⌘F by Pashto spelling or Roman input.
Shared calls run in both engines. Virtual calls use temporary browser data.
Native calls require the installed toolchain. <a href="catalog.json">JSON</a></p>
<div><table><thead><tr><th>کار</th><th>رومن</th><th>ځاے</th><th>تفصيل</th></tr></thead><tbody>''']
    labels = {"shared": "دواړه", "native": "کمپيوټر", "virtual": "تمرين"}
    for item in data["entries"]:
        name = html.escape(item["module"] + "." + item["name"])
        parts.append(f'<tr><td><bdi>{name}</bdi></td><td dir="ltr">{html.escape(item["roman"])}</td>'
                     f'<td>{labels[item["capability"]]}</td>'
                     f'<td lang="en" dir="ltr">{html.escape(item["note"])}</td></tr>')
    parts.append("</tbody></table></div></html>")
    (dest / "catalog.html").write_text("\n".join(parts))
