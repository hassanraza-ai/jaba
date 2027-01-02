# P5 · Browser and native compatibility

[Roadmap](README.md) · [Practice baseline](../v0.11.md) · [Editor evidence](../editor-experience.md)

**In progress for v0.16.** Compare P1 and P4 behavior in a browser sandbox. Do not give lesson code direct access to host files, processes or credentials.

- [ ] Classify every operation as equivalent, browser adaptation, native only or unavailable. Display the reason, expected differences and next step at the call site and in the catalog.
- [ ] Run the same accepted programs, invalid ownership pairs, integer faults and mixed-script diagnostics through the native compiler and WebAssembly. Compare stdout, errors and source ranges, including emoji. Document intentional differences.
- [ ] Check virtual files, offline project editing, ZIP import and export, interrupted cache updates, storage denial, repeated runs, worker limits, Stop and recovery. No invalid import may overwrite an existing draft.
- [ ] Exercise the 15 practice exercises and 13 workbook lessons, including native round trips of exported work. Test Chromium, Firefox and WebKit, narrow and wide layouts, keyboard use and touch. Record real-device evidence separately.
- [ ] Version the worker, runtime, catalog and guide together. Verify clean and upgraded offline caches against the staged files. Retain the previous complete set for rollback. Recheck the live site only after an authorized deployment.
