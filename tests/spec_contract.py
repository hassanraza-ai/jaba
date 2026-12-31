"""Execute the numbered v1 development rules. Run only on a trusted checkout."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SPEC = ROOT / "plan/spec-v1"
sys.path.insert(0, str(ROOT / "scripts"))
from catalog_matrix import catalog

SUITES = {
    "cli", "modules", "projects", "migrate", "lsp", "packages", "interop",
    "python_bridge", "tasks", "channels", "locks", "schedules", "outcomes",
    "precision", "standard", "containers", "storage",
}


def tables(write):
    entries = catalog()["entries"]
    words = [line.split() for line in (ROOT / "crates/input/src/words.txt").read_text().splitlines()
             if line.strip()]
    vocab = ["# Roman input · v1 draft 1", "",
             "[Rule L02](README.md#l02) · [Input data](../../crates/input/src/words.txt)", "",
             "Select a Roman hint explicitly. Source files contain the spelling in the second column.",
             "", "| Hint | Spelling |", "| --- | --- |"]
    for key, spelling in words:
        vocab.append(f"| `{key}` | `{spelling}` |")
    library = ["# Standard calls · v1 draft 1", "",
               "[Rule B01](README.md#b01) · [Reference](../../docs/reference.md) · "
               "[Signature checks](../../tests/matrix.py)", "",
               "Every row is subject to B01. Bracketed results use the catalog's internal type notation. "
               "Checked means نتيجه, Maybe means امکان. Ampersands inside these wrappers describe the "
               "catalog representation. Ints and Texts are arrays. Item, key, value and callback types "
               "come from the corresponding collection. Shared calls can run in practice. Virtual calls "
               "use browser data. Native calls require a host and sometimes an optional provider.", "",
               "| Call | Roman | Arguments | Result | Host |",
               "| --- | --- | --- | --- | --- |"]
    for entry in entries:
        args = ", ".join(entry["arguments"]) or "—"
        library.append(f"| `{entry['module']}.{entry['name']}` | `{entry['roman']}` | "
                       f"{args} | {entry['result']} | {entry['capability']} |")
    for name, lines in [("words", vocab), ("library", library)]:
        path = SPEC / (name + ".md")
        content = "\n".join(lines) + "\n"
        if write:
            path.write_text(content)
        elif path.read_text() != content:
            raise SystemExit(f"{path.name} drifted. Review the change before --write-tables.")
    print(len(words), "input entries and", len(entries), "library signatures", flush=True)


def run(cli, folder, *args, status=0):
    result = subprocess.run([cli, *args], cwd=folder, capture_output=True,
                            stdin=subprocess.DEVNULL, timeout=60)
    assert result.returncode == status, (args, result.returncode, result.stderr.decode())
    return result


def execute(cli, folder, key, source, expected, reject=False):
    path = folder / (key + ".jaba")
    path.write_bytes(source.encode("utf-8"))
    if reject:
        result = run(cli, folder, "wagora", path, "--diagnostics=machine", status=1)
        fault = json.loads(result.stderr.splitlines()[0])
        assert fault["code"] == expected.strip(), (key, fault)
        assert 0 <= fault["start"] <= fault["end"] <= path.stat().st_size, key
    else:
        result = run(cli, folder, "wachalawa", path)
        assert result.stdout == expected.encode("utf-8"), (key, result.stdout.decode(), expected)
    assert path.read_bytes() == source.encode("utf-8")


def check(cli, folder):
    text = (SPEC / "README.md").read_text()
    blocks = re.split(r"^### ", text, flags=re.M)[1:]
    seen, suites = set(), set()
    for block in blocks:
        key = block.split()[0]
        assert re.fullmatch("[A-Z][0-9]{2}", key) and key not in seen, key
        seen.add(key)
        examples = re.findall(r"^```(\w+)\n(.*?)^```$", block, flags=re.M | re.S)
        kinds = [kind for kind, _ in examples]
        if kinds == ["suites"]:
            names = set(examples[0][1].split())
            assert names and names <= SUITES, key
            for name in names:
                assert (ROOT / "tests" / (name + ".py")).is_file()
                assert f"../../tests/{name}.py" in block, (key, name)
            suites.update(names)
        elif kinds == ["ownership"]:
            assert examples[0][1].strip() == "ownership.json", key
            pairs = json.loads((ROOT / "tests/ownership.json").read_text())
            assert pairs
            for i, pair in enumerate(pairs):
                execute(cli, folder, f"{key}_{i}", pair["valid"], pair["output"] + "\n")
                execute(cli, folder, f"{key}_{i}_bad", pair["invalid"], pair["code"], True)
        elif kinds == ["example", "output"]:
            name = examples[0][1].strip()
            assert re.fullmatch(r"[a-z_]+\.jaba", name), name
            source = (ROOT / "examples" / name).read_text()
            execute(cli, folder, key, source, examples[1][1])
        elif kinds in (["jaba", "output"], ["jaba", "reject"]):
            execute(cli, folder, key, examples[0][1], examples[1][1], kinds[1] == "reject")
        else:
            raise AssertionError((key, kinds))
        print(key, "linked" if kinds == ["suites"] else "passed", flush=True)
    assert suites == SUITES, SUITES - suites
    assert seen == set((SPEC / "rules.txt").read_text().split()), seen
    for doc in SPEC.glob("*.md"):
        for target in re.findall(r"\]\(([^)]+)\)", doc.read_text()):
            name, _, fragment = target.partition("#")
            dest = doc.parent / name if name else doc
            assert dest.exists(), (doc, target)
            if dest.resolve() == SPEC / "README.md" and fragment:
                assert fragment.upper() in seen, (doc, target)
    print(len(seen), "numbered rules including", len(suites), "linked suites")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", nargs="?", type=Path)
    parser.add_argument("--write-tables", action="store_true")
    parser.add_argument("--suites", action="store_true")
    parser.add_argument("--matrix", action="store_true")
    args = parser.parse_args()
    if not __debug__:
        parser.error("Assertions are required")
    tables(args.write_tables)
    if not args.cli:
        if not args.write_tables or args.suites or args.matrix:
            parser.error("provide the path to the compiler")
        return
    cli = args.cli.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="اصول ") as d:
        check(cli, Path(d))
    if args.matrix:
        bundle = json.loads((ROOT / "dist/playground/catalog.json").read_text())
        assert bundle == catalog(), "Rebuild the playground first"
        result = json.loads(subprocess.check_output(
            [sys.executable, "tests/matrix.py", cli], cwd=ROOT, timeout=300))
        assert len(result["diagnostics"]) == len(bundle["entries"])
        print(len(result["diagnostics"]), "catalog rejection checks passed")
    if args.suites:
        for suite in sorted(SUITES):
            subprocess.run([sys.executable, f"tests/{suite}.py", cli], cwd=ROOT,
                           timeout=600, check=True)


if __name__ == "__main__":
    main()
