# P5 · Browser and native compatibility

[Roadmap](README.md) · [Practice baseline](../v0.11.md) · [Editor evidence](../editor-experience.md)

**In progress for v0.16.** Compare P1 and P4 behavior in a browser sandbox. Do not give lesson code direct access to host files, processes or credentials.

- [x] Classify every operation as equivalent, browser adaptation, native only or unavailable. Display the reason, expected differences and next step at the call site and in the catalog.
- [x] Run the same accepted programs, invalid ownership pairs, integer faults and mixed-script diagnostics through the native compiler and WebAssembly. Compare stdout, errors and source ranges, including emoji. Document intentional differences.
- [ ] Check virtual files, offline project editing, ZIP import and export, interrupted cache updates, storage denial, repeated runs, worker limits, Stop and recovery. No invalid import may overwrite an existing draft.
- [ ] Exercise the 15 practice exercises and 13 workbook lessons, including native round trips of exported work. Test Chromium, Firefox and WebKit, narrow and wide layouts, keyboard use and touch. Record real-device evidence separately.
- [ ] Version the worker, runtime, catalog and guide together. Verify clean and upgraded offline caches against the staged files. Retain the previous complete set for rollback. Recheck the live site only after an authorized deployment.

## Call-site and parity checkpoint

[Checked IR](../../playground/engine/src/lib.rs) provides each resolved call, source location and catalog ID. The [practice panel](../../playground/site/capabilities.js) links to that call and its example, including calls in branches that have not executed. [The guide](../../docs/development.md#will-this-program-run-here) describes all four outcomes. A virtual directory listing outside `"."` now returns a checked Pashto error. It cannot access a host directory.

The [native producer](../../tests/matrix.py) and [WebAssembly comparison](../../tests/matrix.mjs) matched 173 catalog diagnostic spans and 62 paired programs locally. The pairs cover eight ownership cases in both forms, eleven diagnostics with repairs, two mixed-script rejections, twelve batches with 240 integer pairs, nine arithmetic faults and an emoji-prefixed fault. Compiler diagnostics include byte ranges, text and suggestions. Runtime faults compare the code, line, column and output up to the fault. A native absolute path ends in the practice path. Runtime trace formatting is host-specific.

Chromium verified all 173 call identities, the 59 host refusals, the keyboard and emulated Pixel 5 paths, and the anonymous download test. The mobile driver initially sent no text event after a reset dialog. The regression test now presses Home before committing the two-line input and checks that both lines reached the editor. Worker memory stayed at 6,750,208 bytes at runs 10 and 180. Next verify offline rollback, storage failures and native replay of exports.
