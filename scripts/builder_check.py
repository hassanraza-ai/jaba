"""Compare a new builder with the frozen local rehearsal. Never rewrite its baseline."""
from hashlib import sha256
import json
from pathlib import Path
import sys


def compare(prior, current):
    for key in ("schema", "status", "host", "kit_id", "compiler", "source",
                "source_index", "docs_requirements"):
        if prior[key] != current[key]:
            raise ValueError(f"Different build input: {key}")
    changes = []
    for section in ("components", "guide", "packages", "tools"):
        before, now = prior[section], current[section]
        if set(before) != set(now):
            raise ValueError(f"Different inventory: {section}")
        for name in sorted(before):
            if before[name] != now[name]:
                changes.append(f"{section}/{name}")
    for key in ("manifest", "system", "python"):
        if prior[key] != current[key]:
            changes.append(key)
    return changes


if __name__ == "__main__":
    baseline = Path("plan/candidate-linux.json").read_bytes()
    if sha256(baseline).hexdigest() != "6369af1feed655f68c3266e00dcf9668f821394844e9283332a3910994ecbc21":
        sys.exit("Unexpected local provenance")
    record = Path(sys.argv[1]).read_bytes()
    changes = compare(json.loads(baseline), json.loads(record))
    print("Builder record", sha256(record).hexdigest())
    print(record.decode())
    if changes:
        print("Local comparison differs. Keep distribution on hold for review.", *changes, sep="\n")
    else:
        print("Local comparison matched all recorded components")
