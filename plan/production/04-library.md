# P4 · Standard library maturity

[Roadmap](README.md) · [Catalog inventory](../catalog-inventory.md) · [Library design](../stdlib.md)

**In progress for v0.14.** Use P1 ownership and fault rules, P3 costs and application requirements. Support a library operation only where a working implementation and tests exist.

- [ ] Generate an inventory of public names, both input forms, signatures, ownership, errors, side effects, host support, dependencies, status and example links. Compare it against compiler resolution, runtime dispatch, completion, browser catalog and docs. Fail on a missing supported row.
- [ ] Prioritize Unicode text and Pashto digits, collections, decimal and date operations, files, JSON, CSV, SQLite, networking, tasks, cancellation and foreign data. Use a school report or shop receipt to show how operations compose.
- [ ] For every supported operation check a success, boundary and rejected or failed case. Cover invalid text, empty collections, overflow, unavailable files, partial writes, timeouts and resource release where applicable.
- [ ] Run portable examples on all claimed native targets and in the P5 browser matrix. Mark native-only operations and optional providers explicitly. A missing provider must leave the core usable.
- [ ] Record compatibility changes in P10 with migration examples. Ship a searchable catalog, executable lessons and a list of gaps. Defer an incomplete operation with a clear diagnostic.
