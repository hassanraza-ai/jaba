# حساب · Decimal ledger

Use this optional example in an empty writable copy on Ubuntu with the matching development compiler, CPython 3.12 and the system time zone database. The spreadsheet adapter uses openpyxl 3.1.5 from a private environment. See its installed MIT notice and dependency notices. No spreadsheet runtime is bundled into the compiler. Browser practice cannot launch the worker or manage local files.

```sh
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install -r requirements.txt
jaba jor kra --offline -o ledger
./ledger write entries.txt 'زما حساب.xlsx'
./ledger check entries.txt 'زما حساب.xlsx'
```

Both commands print `ټول — 14.34`. The text input contains up to 1,000 amounts, one per line. Use one digit family per number, an ASCII decimal point and at most six fractional digits. Each amount must be within ±1,000,000. The [Jaba program](src/main.jaba) rounds each line independently to two places with ties to even. For example, 1.005 becomes 1.00 and 1.015 becomes 1.02. It passes the integer minor units to the checked `راپور` (rapor) call.

Each row contains a sequence number, minor units and a running total. The adapter rereads the staged workbook and compares each cell before publishing it with a hard link to an unused file name. Use a local filesystem that supports hard links. A second write to an existing name fails. The check command compares a previous workbook against the input, rejects formulas and reports the first differing row. Use small trusted files produced by this project.

## One foreground job

```sh
python3 schedule.py 2024-03-10T07:00:00+00:00 America/New_York entries.txt replay.xlsx
```

The timestamp must include an offset. The named zone controls the displayed time. This past example prints `2024-03-10T03:00:00-04:00` and runs immediately. For a future instant, keep the terminal open. Ctrl+C or SIGTERM while waiting cancels with status 130 before launch. Once launched, check the output file before retrying. The helper passes a separate argument list and waits up to 30 seconds. It installs no service or recurring task.

[Automated checks](../../tests/ledger.py) cover Unicode paths, all three digit families, one malformed mixed number, altered cells, formula rejection, duplicate output paths, a future cancellation and a daylight saving boundary. Tests use disposable copies.
