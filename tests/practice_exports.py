"""Replay the 15 exercise ZIPs created by the real practice download button."""
from pathlib import Path
import json
import subprocess as sp
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile


EXERCISES = {
    "score": "حسن — 18",
    "salam": "سلام دنيا",
    "marks": "3\n2\n39",
    "loops": "35",
    "decimals": "37.5\n0.3\n5.36\n2.34\n-2",
    "event": "7\nحسن — 18\nغيرحاضر",
    "traits": "سلام حسن\nسلام عمر",
    "loans": "حسن\nعمر\nعمر\nحسن",
    "collections": "12\n15\n12\n15\nسلام عمر",
    "traffic": "ودرېږه\nپام کوه\nځه",
    "register": "حسن — 1",
    "report": "حسن 12\nعمر 15\nټول 27\n13.5",
    "stats": "اوسط ۱۳.۰\n۲۰۲۴-۰۲-۲۹",
    "school": "18\n20",
    "read": "ليک — حسن"
}


def replay(cli, folder):
    examples = json.loads(Path("dist/playground/examples.json").read_text())
    for name, expected in EXERCISES.items():
        files = {"src/main.jaba": examples[name], "stdin.txt": "حسن" if name == "read" else ""}
        if name == "school":
            files["src/حساب.jaba"] = examples["module"]
        if name == "register":
            files["register.txt"] = "عمر\nحسن\n"
        if name == "report":
            files["scores.csv"] = "حسن,12\nعمر,15\n"
        with ZipFile(folder / (name + ".zip")) as z, TemporaryDirectory() as work:
            files["jaba.toml"] = ('[package]\nname = "practice"\nversion = "0.1.0"\n'
                                  'compiler = "0.6.0"\nentry = "src/main.jaba"\n')
            assert sorted(z.namelist()) == sorted("practice/" + f for f in files)
            for filename, want in files.items():
                raw = z.read("practice/" + filename)
                assert raw == want.encode(), (name, filename, raw[:60])
                p = Path(work) / filename
                p.parent.mkdir(exist_ok=True)
                p.write_bytes(raw)
            result = sp.run([cli, "wachalawa"], cwd=work, input=files["stdin.txt"],
                            text=True, capture_output=True, timeout=45)
            assert (result.returncode, result.stdout, result.stderr) == (0, expected + "\n", ""), (name, result)
    print(folder, len(EXERCISES), "native ZIP replays passed")


if __name__ == "__main__":
    replay(Path(sys.argv[1]).resolve(strict=True), Path(sys.argv[2]))
