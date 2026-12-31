"""Round-trip only small workbooks produced by this project."""
from pathlib import Path
import os
import tempfile
from zipfile import ZipFile

from openpyxl import Workbook, load_workbook

HEAD = ("قطار", "پيسې", "ټول")
TITLE = "حساب"


def read(path, values):
    if path.is_symlink() or not path.is_file() or path.stat().st_size > 2**20:
        raise ValueError("د فايل حد")
    with ZipFile(path) as archive:
        members = archive.infolist()
        if len(members) > 64 or sum(m.file_size for m in members) > 4 * 2**20:
            raise ValueError("د فايل حد")
    book = load_workbook(path, read_only=True, data_only=False, keep_links=False)
    try:
        if book.sheetnames != [TITLE]:
            raise ValueError("د پاڼې نوم")
        sheet = book[TITLE]
        if sheet.max_row != len(values) + 1 or sheet.max_column != 3:
            raise ValueError("د قطار حد")
        rows = sheet.iter_rows(values_only=True)
        if next(rows) != HEAD:
            raise ValueError("ستنې")
        total = 0
        for index, (row, expected) in enumerate(zip(rows, values, strict=True), 1):
            total += expected
            if any(type(v) is not int for v in row) or row != (index, expected, total):
                raise ValueError(f"ناسم قطار {index}")
        return total
    finally:
        book.close()


def reconcile(action, name, values):
    path = Path(name)
    if path.suffix.lower() != ".xlsx" or not 1 <= len(values) <= 1000:
        raise ValueError("د فايل نوم يا قطارونه وګوره")
    if action == "check":
        return read(path, values)
    if action != "write":
        raise ValueError("write | check")
    book = Workbook()
    sheet = book.active
    sheet.title = TITLE
    sheet.sheet_view.rightToLeft = True
    sheet.append(HEAD)
    total = 0
    for index, value in enumerate(values, 1):
        total += value
        sheet.append([index, value, total])
    try:
        with tempfile.TemporaryDirectory(dir=path.parent) as folder:
            stage = Path(folder) / "ledger.xlsx"
            book.save(stage)
            checked = read(stage, values)
            # No clobber, even if another process created the name during export.
            os.link(stage, path)
            return checked
    finally:
        book.close()
