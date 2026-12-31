"""Preview a closed copy of the v0.6 classroom example. Never edit its database."""

import argparse
from contextlib import closing
import csv
import io
import json
from pathlib import Path
import sqlite3


def read_ids(path):
    ids, seen = {}, set()
    with path.open(encoding="utf-8", newline="") as file:
        for row in csv.reader(file, strict=True):
            if len(row) != 2:
                raise ValueError("expected two columns per row (name,ID)")
            name, number = row
            if not number.isascii() or not number.isdecimal() or len(number) > 19:
                raise ValueError("supply a positive ASCII integer ID")
            student = int(number)
            if not 1 <= student <= 2**63 - 1 or student in seen or name in ids:
                raise ValueError("duplicate name, duplicate ID or out-of-range ID")
            ids[name] = student
            seen.add(student)
            if len(ids) > 1000:
                raise ValueError("a single import accepts up to 1000 pupils")
    return ids


def convert(database, mapping):
    ids = read_ids(mapping)
    uri = database.resolve(strict=True).as_uri() + "?mode=ro"
    with closing(sqlite3.connect(uri, uri=True)) as connection:
        connection.execute("PRAGMA trusted_schema=OFF")
        tables = connection.execute(
            "SELECT type, name FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%'"
        ).fetchall()
        if tables != [("table", "scores")]:
            raise ValueError("expected only the classroom scores table")
        rows = connection.execute("SELECT name, mark FROM scores LIMIT 1001").fetchall()
    if not rows or len(rows) != len(ids):
        raise ValueError("provide exactly one ID for each pupil in a nonempty classroom")
    result = []
    for name, mark in rows:
        if not isinstance(name, str) or not name.strip() or "\0" in name or name not in ids:
            raise ValueError("blank, duplicate, invalid or unmapped pupil name")
        if type(mark) is not int or not 0 <= mark <= 100:
            raise ValueError("resolve missing or invalid marks before migrating")
        result.append(dict(id=ids.pop(name), name=name, state="حاضر", mark=mark))
    return sorted(result, key=lambda item: item["id"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("database", type=Path)
    parser.add_argument("mapping", type=Path, help="reviewed UTF-8 CSV of exact names and IDs")
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--write-new", type=Path, help="create a new roster CSV")
    action.add_argument("--check-report", type=Path, help="verify exported roster JSON")
    args = parser.parse_args()
    try:
        rows = convert(args.database, args.mapping)
        if args.write_new:
            buf = io.StringIO(newline="")
            writer = csv.writer(buf)
            for row in rows:
                writer.writerow([row["id"], row["name"], row["state"], row["mark"]])
            with args.write_new.open("xb") as out:
                out.write(buf.getvalue().encode("utf-8"))
            print(f"Created {len(rows)} rows")
        elif args.check_report:
            observed = json.loads(args.check_report.read_text(encoding="utf-8"))
            if json.dumps(observed, sort_keys=True) != json.dumps(rows, sort_keys=True):
                raise ValueError("report differs from the mapped classroom")
            print(f"Verified {len(rows)} rows")
        else:
            print(json.dumps(rows, ensure_ascii=False, indent=2))
    except (ValueError, csv.Error, OSError, sqlite3.Error) as exc:
        parser.exit(1, f"Classroom upgrade failed — {exc}\n")


if __name__ == "__main__":
    main()
