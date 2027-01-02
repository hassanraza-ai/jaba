# P4 · Standard library maturity

[Roadmap](README.md) · [Catalog inventory](../catalog-inventory.md) · [Library design](../stdlib.md)

**In progress for v0.14.** Use P1 ownership and fault rules, P3 costs and application requirements. Support a library operation only where a working implementation and tests exist.

- [x] Generate an inventory of public names, both input forms, signatures, ownership, errors, side effects, host support, dependencies, status and example links. Compare it against compiler resolution, runtime dispatch, completion, browser catalog and docs. Fail on a missing supported row.
- [x] Prioritize Unicode text and Pashto digits, collections, decimal and date operations, files, JSON, CSV, SQLite, networking, tasks, cancellation and foreign data. Use a school report or shop receipt to show how operations compose.
- [ ] For every supported operation check a success, boundary and rejected or failed case. Cover invalid text, empty collections, overflow, unavailable files, partial writes, timeouts and resource release where applicable.
- [x] Run portable examples on all claimed native targets and in the P5 browser matrix. Mark native-only operations and optional providers explicitly. A missing provider must leave the core usable.
- [x] Record compatibility changes in P10 with migration examples. Ship a searchable catalog, executable lessons and a list of gaps. Defer an incomplete operation with a clear diagnostic.

## Input and terminal checkpoint

The current compiler declares 173 calls across 31 modules. The earlier 167-call snapshot predates six additions. Five modules lacked explicit Roman composer hints. The [editor test](../../crates/jaba/src/server/assistance.rs) now checks that completion lists include each module and member when its hint is typed. Closing the reader of `jaba kitabtoon` early reproduced a broken-pipe panic. The catalog writer now treats a closed pipe as a normal stop and propagates other errors. Strict Clippy, 72 Rust tests, the editor contract and 144 language-server exchanges passed. Inventory and cross-host execution follow.

## Portable checkpoint

[Portable examples](../../scripts/library_cases.py) exercise 105 shared operations and nine practice adaptations. [The native runner](../../tests/library_contract.py) passed 173 exact J2008 signature rejections and 233 output checks on Ubuntu. Chromium ran those same examples through the practice worker including the [marksheet](../../examples/marksheet/src/main.jaba) and [receipt](../../examples/receipt/src/main.jaba) lessons. Hosted desktop and browser checks are next. Native services need their own fixtures.

## Native and browser checkpoint

The [Ubuntu](https://github.com/hassanraza-ai/jaba/actions/runs/53246854179), [Windows x64, Intel and Apple Silicon Mac](https://github.com/hassanraza-ai/jaba/actions/runs/53246854343) and [Chromium, Firefox and WebKit](https://github.com/hassanraza-ai/jaba/actions/runs/53246854273) runs passed at 51baf12. These are automated host checks. The browser workers ran the same two lessons and operation cases as the native compilers.

[Native boundary probes](../../tests/library_native_cases.py) exposed a false success when creating an empty directory name. The fix returns a checked Pashto error. The [migration example](10-compatibility.md#p4-input-compatibility) covers the current directory. Both build modes passed the 59 host-only probes locally after correction. Strict Clippy and 73 Rust tests passed, including interrupted replacement, concurrent creation and [audio discovery without physical hardware](../../crates/runtime/src/sound.rs). Missing device and font fixtures leave core computations available.

## Search and contract checkpoint

The [generator](../../scripts/catalog_matrix.py) reads the compiler declarations and requires a purpose, input hints and fixtures for each operation. The [offline guide](../../docs/library.md) and practice catalog share the same entries. Search for `average`, `awsat` or `اوسط` and expand the result. [Compiler checks](../../tests/library_contract.py) compare each signature, while [practice checks](../../tests/practice_access.py) compare the JSON, HTML and input dictionary and exercise each native-only diagnostic.

Locally Chromium passed search, both lessons and 59 J6502 diagnoses. Ubuntu passed 173 exact signature checks, 233 output checks and the native fixture checks in both modes. The [migration note](10-compatibility.md#p4-input-compatibility) and [limits](../../docs/library.md#where-the-library-stops) describe the changes. Final hosted checks follow.

## Example verification checkpoint

At 74a2da0 the generated catalog and offline guide passed [hosted documentation checks](https://github.com/hassanraza-ai/jaba/actions/runs/53266239555). A local omission check removed each operation and each fixture separately in memory. All 346 omissions failed generation or validation. New regression checks type-check all 59 native snippets without executing their side effects. [The rendered introduction](../../tests/guide.py) printed `50.0` and `لړۍ تشه ده` for the two class lists. Full host verification remains in progress.
