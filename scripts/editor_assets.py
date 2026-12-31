"""Regenerate offline editor data from the compiler sources."""

import json
import re
import sys
import subprocess
import tempfile
from pathlib import Path

root = Path(__file__).resolve().parents[1]
out = root / "editors/vscode"


def write(name, obj):
    text = json.dumps(obj, ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv:
        assert (out / name).read_text() == text, name
    else:
        (out / name).write_text(text)


pairs = [
    s.split() for s in (root / "crates/input/src/words.txt").read_text().splitlines()
]
glosses = dict(
    row.split(" ", 1)
    for row in (root / "crates/input/src/glosses.txt").read_text().splitlines()
)
assert set(glosses) == {w for k, w in pairs}
examples = dict(
    row.split(" ", 1)
    for row in (root / "crates/input/src/examples.txt").read_text().splitlines()
)
assert examples.keys() == glosses.keys()
assert all(w in code for w, code in examples.items())
write(
    "words.json",
    [[k, w, glosses[w], examples[w]] for k, w in dict.fromkeys(map(tuple, pairs))],
)
catalog = (root / "crates/catalog/src/lib.rs").read_text()
names = re.findall(r'^\s*\w+ "[^"]+" "([^"]+)" "', catalog, re.M)
assert len(names) > 100
grammar = {
    "name": "Jaba",
    "scopeName": "source.jaba",
    "patterns": [
        {"name": "comment.line.number-sign.jaba", "match": "#.*$"},
        *[
            {
                "name": "string.quoted.jaba",
                "begin": q,
                "end": q,
                "patterns": [
                    {"name": "constant.character.escape.jaba", "match": r"\\."}
                ],
            }
            for q in ['"', "'"]
        ],
        {
            "name": "invalid.illegal.direction.jaba",
            "match": r"[\x{202A}-\x{202E}\x{2066}-\x{2069}]",
        },
        {"name": "constant.numeric.jaba", "match": r"\b\p{Nd}+(?:\.\p{Nd}+)?\b"},
    ],
}
lookup = dict(pairs)


def pashto(keys):
    return [lookup[k] for k in keys.split()]


# The type introducer remains an ordinary identifier outside a signature.
grammar["patterns"].append(
    {"name": "storage.type.jaba", "match": r"\b" + lookup["kar"] + r"(?=\s*\()"}
)
for kind, words in [
    ("constant.language", pashto("sam nasam ghalat sahi rishtya darogh")),
    ("storage.type", pashto("leek shmera harf lar ho_na qism imkan natija")),
    (
        "keyword.control",
        pashto(
            "kar_oka ka no gani da har pa ke tar so na pore wapas warka dawam wadrega wagora jorka intikhab rawra barkha khkara pat khasiyat amali_kra badledunkay takalay"
        ),
    ),
    (
        "support.function",
        names + pashto("walika walola majmoa ogdwalay shmer naqal qarz hawala intiqal"),
    ),
]:
    grammar["patterns"].append(
        {
            "name": kind + ".jaba",
            "match": r"\b(?:" + "|".join(sorted(set(words))) + r")\b",
        }
    )
write("jaba.tmLanguage.json", grammar)

samples = {
    "kar_oka": "کار_وکړه ${1:جمع_کړه}(a، b)\n    ${2:a + b}\nوليکه(${1:جمع_کړه}(1، 2))",
    "ka": 'که ${1:سم} نو\n    وليکه("${2:هو}")\nګنې\n    وليکه("${3:نه}")',
    "har": "د هر x په [${1:1، 2}] کښې\n    وليکه(x)",
    "jorka": 'جوړ_کړه ${1:کس}\n    ښکاره نوم: ليک\nوليکه(${1:کس}("حسن").نوم)',
    "wagora": 'وګوره وړوکے([${1:1، 2}])\n    شته(x)\n        وليکه(x)\n    نشته\n        وليکه("تش")',
    "natija": 'وګوره شمېره_ولوله("${1:12}")\n    کامياب(x)\n        وليکه(x)\n    غلطي(e)\n        وليکه(e)',
    "test": "وليکه(${1:1 + 1} == ${2:2})",
}
write(
    "snippets.json",
    {
        k: {
            "prefix": "jb_" + k,
            "body": v.splitlines(),
            "description": v.splitlines()[0],
        }
        for k, v in samples.items()
    },
)
if "--cli" in sys.argv:
    with tempfile.TemporaryDirectory(prefix="زده کړه ") as tmp:
        for k, v in samples.items():
            file = Path(tmp) / (k + ".jaba")
            file.write_text(re.sub(r"\$\{\d+:([^}]+)\}", r"\1", v) + "\n")
            subprocess.run(
                [sys.argv[sys.argv.index("--cli") + 1], "wagora", file], check=True
            )
print(
    len(pairs), "Roman hints,", len(names), "library entries,", len(samples), "snippets"
)
