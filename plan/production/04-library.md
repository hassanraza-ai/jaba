# P4 · Standard library maturity

[Roadmap](README.md) · [Catalog inventory](../catalog-inventory.md) · [Library design](../stdlib.md)

**In progress for v0.14.** Use P1 ownership and fault rules, P3 costs and application requirements. Support a library operation only where a working implementation and tests exist.

- [ ] Generate an inventory of public names, both input forms, signatures, ownership, errors, side effects, host support, dependencies, status and example links. Compare it against compiler resolution, runtime dispatch, completion, browser catalog and docs. Fail on a missing supported row.
- [ ] Prioritize Unicode text and Pashto digits, collections, decimal and date operations, files, JSON, CSV, SQLite, networking, tasks, cancellation and foreign data. Use a school report or shop receipt to show how operations compose.
- [ ] For every supported operation check a success, boundary and rejected or failed case. Cover invalid text, empty collections, overflow, unavailable files, partial writes, timeouts and resource release where applicable.
- [ ] Run portable examples on all claimed native targets and in the P5 browser matrix. Mark native-only operations and optional providers explicitly. A missing provider must leave the core usable.
- [ ] Record compatibility changes in P10 with migration examples. Ship a searchable catalog, executable lessons and a list of gaps. Defer an incomplete operation with a clear diagnostic.

## Input and terminal checkpoint

The current compiler declares 173 calls across 31 modules. The earlier 167-call snapshot predates six additions. Five modules lacked explicit Roman composer hints. The [editor test](../../crates/jaba/src/server/assistance.rs) now checks that completion lists include each module and member when its hint is typed. Closing the reader of `jaba kitabtoon` early reproduced a broken-pipe panic. The catalog writer now treats a closed pipe as a normal stop and propagates other errors. Strict Clippy, 72 Rust tests, the editor contract and 144 language-server exchanges passed. Inventory and cross-host execution follow.

## Portable checkpoint

[Portable examples](../../scripts/library_cases.py) exercise 105 shared operations and nine practice adaptations. [The native runner](../../tests/library_contract.py) passed 173 exact J2008 signature rejections and 233 output checks on Ubuntu. Chromium ran those same examples through the practice worker including the [marksheet](../../examples/marksheet/src/main.jaba) and [receipt](../../examples/receipt/src/main.jaba) lessons. Hosted desktop and browser checks are next. Native services need their own fixtures.
