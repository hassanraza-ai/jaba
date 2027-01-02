"""Check all host-only dispatch paths, including missing optional providers."""
from pathlib import Path
import sys
from catalog_cases import Cases, cli

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from catalog_matrix import catalog
from library_native import native
from library_cases import render

entries = {e["operation"]: e for e in catalog()["entries"] if e["capability"] == "native"}
# Some integration tests build a project instead of embedding the Jaba call.
projects = {
    "Bars": "examples/chart/src/main.jaba",
    "Form": "examples/window/src/main.jaba",
    "Serve": "examples/classroom/src/main.jaba",
    "Routes": "examples/roster/storage/src/routes.jaba",
    **dict.fromkeys(("Play", "RecordSound", "Events"), "tests/device/src/main.jaba"),
}
probes = native()
assert entries.keys() == probes.keys()
t = Cases(" ".join(sorted({e["module"] for e in entries.values()})))
t.program.append("""کار_وکړه square(x: پوره شمېره) -> هو_نه
    x * x >= 0""")
# Type-check the catalog's actual snippets without executing side effects such
# as Exit, connecting to a service or opening the user's microphone.
examples = [*t.program, 'path = "."']
for op, (normal, args, suite) in probes.items():
    row = entries[op]
    assert Path(suite).is_file(), suite
    fixture = Path(projects.get(op, suite))
    name = f'{row["module"]}.{row["name"]}'
    assert name + "(" in fixture.read_text(encoding="utf-8"), (op, fixture)
    show = "اوږدوالے(@)" if row["result"] in ("Checked(&Ints)", "Checked(&Texts)") else "@"
    snippet = render(row, normal, show)
    assert row["example"] in snippet
    examples.append(snippet)
    call = f"{name}({args})"
    if op == "Freeze":
        t.plain(call, "9223372036854775807")
    elif op in ("Restore", "Now", "Elapsed"):
        t.plain(call + " >= 0", "سم")
    elif op in ("Context", "SqlVersion"):
        t.plain(f"اوږدوالے({call}) > 0", "سم")
    elif "Maybe" in row["result"]:
        t.program.append(render(row, args, "@"))
        t.expected.append("!")
    elif op == "Device":
        t.add(call, "سم", "اوږدوالے(x) > 0", 'e == "د غږ وسيله نشته"')
    elif op == "TempDir":
        t.add(call, "سم", "اوږدوالے(x) > 0")
    elif op == "Stderr":
        t.add(call, "سم")
    else:
        t.add(call, "سم", "ناسم", "اوږدوالے(e) > 0")
t.entry.write_text("\n".join(examples) + "\n", encoding="utf-8")
t.run(cli, "wagora")
print(len(probes), "native example calls type-checked")
t.plain('1 + 1', "2")
for flags in ([], ["--release"]):
    t.build(*flags)
    t.check(t.run("./app", stderr="\n", env={"JABA_FONTS": "/missing", "DISPLAY": "", "SDL_AUDIODRIVER": "missing"}))
    print(len(probes), "native boundaries and recovery passed", flags)
t.close()
