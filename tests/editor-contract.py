"""Run the offline setup doctor and check alias coverage without a GUI."""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

cli = Path(sys.argv[1]).resolve()


def doctor(folder, binary, paths=False):
    args = [
        sys.executable,
        "scripts/editor_doctor.py",
        str(folder),
        "--compiler",
        str(binary),
    ]
    if paths:
        args.append("--show-paths")
    result = subprocess.run(
        args, stdout=subprocess.PIPE, check=False, text=True, timeout=15
    )
    info = json.loads(result.stdout)
    assert bool(result.returncode) != info["ok"]
    return info


with tempfile.TemporaryDirectory(prefix="بل کور ") as tmp:
    root = Path(tmp).resolve()
    assert doctor(root, cli)["mode"] == "single file"
    (root / "jaba.toml").write_text("deliberately invalid")
    info = doctor(root, cli)
    assert info["ok"] and "renameProvider" in info["capabilities"]
    assert "root" not in info and "compiler" not in info
    assert Path(doctor(root, cli, True)["root"]) == root
    assert not doctor(root, root / "missing")["ok"]
    assert not doctor(root, "relative")["ok"]
    assert doctor(root, sys.executable)["error"] == "Unexpected compiler version."

data = json.loads(Path("editors/vscode/words.json").read_text())
dictionary = {tuple(row[:2]) for row in data if row[2] and row[1] in row[3]}
words = Path("crates/input/src/words.txt").read_text().splitlines()
assert all(tuple(pair.split()) in dictionary for pair in words)
print(
    "Offline doctor, redaction, missing compiler and all",
    len(words),
    "dictionary rows passed",
)

# Keep the vocabulary used by diagnostic repairs reachable on a Latin
# keyboard. Format a copy of each repair and recheck it through both aliases.
for pair in [
    ("wagora", "وګوره"), ("kar_oka", "کار_وکړه"), ("ghalti", "غلطي"),
    ("kamyab", "کامياب"), ("shta", "شته"), ("nishta", "نشته"),
    ("shmera_walola", "شمېره_ولوله"), ("intiqal", "انتقال"),
    ("naqal", "نقل"), ("leek", "ليک"), ("pora", "پوره"),
]:
    assert pair in dictionary, pair
cases = json.loads(Path(__file__).with_name("diagnostics.json").read_text())
with tempfile.TemporaryDirectory(prefix="غلطي ") as tmp:
    program = Path(tmp) / "سم.jaba"
    for case in cases:
        program.write_text(case["repair"] + "\n")
        subprocess.run([cli, "سينګار_کړه", program], check=True, stdout=subprocess.DEVNULL)
        once = program.read_bytes()
        subprocess.run([cli, "singar_ka", program], check=True, stdout=subprocess.DEVNULL)
        assert program.read_bytes() == once
        for command in ("wagora", "وګوره"):
            subprocess.run([cli, command, program], check=True)
print(len(cases), "repairs passed formatting, repeat formatting and both check commands")
