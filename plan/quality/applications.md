# Q4 · Application maturity

[Quality index](README.md) · [School register S1–S8](../school-application.md) · [Libraries](../v0.10.md)

Build a second small application in ordinary Jaba to challenge the school examples. Use a fictional shop and integer stock. Keep it usable offline without an IDE, paid dependency or account.

- [x] Deliver a stock ledger with receipts, sales, insufficient stock, invalid quantities and a closing report. Include a Pashto guide, example input and exact output. A rejected entry must leave the balance unchanged.
- [x] Check both optimization modes, locked offline operation, empty input, mixed-script numbers, boundary values and a second replay. Compare against an independent calculation and verify input bytes are unchanged.
- [x] Recheck the school register on an installed kit, including rejected edits, commit, rollback, browser export, migration backup and restoration. Preserve synthetic names and distinguish missing marks from zero.

Record friction in the appropriate language or library module before adding APIs. Keep persistence, billing, taxes, multi-user access and real data outside the example. After review, prioritize further applications by what they would uncover beyond these two workflows.

### Shop rehearsal

With the Ubuntu 24.04 c4d6631 release compiler, the [shop](../../examples/shop/README.md) read two products, either comma and all three digit families. The [regression](../../tests/shop.py) passed debug and release with 250 synthetic rows replayed twice per build, empty input, eight malformed or rejected commands per mode and unchanged source, lock, manifest, day and expected output. A separate Python calculation checks every intermediate balance including negative, zero, signed 64-bit extrema and capacity boundaries. The example closes with nine pens and two books. No user data was used.

### Installed and browser replays

The [installed da1f3c1 kit](verification.md) repeated both modes of the shop suite and all 61 register lines including rollback. The S8 rehearsal restored the older database using the previous compiler. The [Chromium workbook](../../tests/course_browser.py) passed on 156.0.8078.79, including 26 ZIP checks, the 11 browser lesson pairs, repair, saving, reimport and reload. SQLite and HTTP are native exercises. The exported S7 project compiled with the installed kit and returned 100 from its saved input. This used local assets and synthetic school data.
