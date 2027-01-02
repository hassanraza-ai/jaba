# P5 · Browser and native compatibility

[Roadmap](README.md) · [Practice baseline](../v0.11.md) · [Editor evidence](../editor-experience.md)

**In progress for v0.16.** Compare P1 and P4 behavior in a browser sandbox. Do not give lesson code direct access to host files, processes or credentials.

- [x] Classify every operation as equivalent, browser adaptation, native only or unavailable. Display the reason, expected differences and next step at the call site and in the catalog.
- [x] Run the same accepted programs, invalid ownership pairs, integer faults and mixed-script diagnostics through the native compiler and WebAssembly. Compare stdout, errors and source ranges, including emoji. Document intentional differences.
- [x] Check virtual files, offline project editing, ZIP import and export, interrupted cache updates, storage denial, repeated runs, worker limits, Stop and recovery. No invalid import may overwrite an existing draft.
- [ ] Exercise the 15 practice exercises and 13 workbook lessons, including native round trips of exported work. Test Chromium, Firefox and WebKit, narrow and wide layouts, keyboard use and touch. Record real-device evidence separately.
- [x] Version the worker, runtime, catalog and guide together. Verify clean and upgraded offline caches against the staged files. Retain the previous complete set for rollback. Recheck the live site only after an authorized deployment.

## Call-site and parity checkpoint

[Checked IR](../../playground/engine/src/lib.rs) provides each resolved call, source location and catalog ID. The [practice panel](../../playground/site/capabilities.js) links to that call and its example, including calls in branches that have not executed. [The guide](../../docs/development.md#will-this-program-run-here) describes all four outcomes. A virtual directory listing outside `"."` now returns a checked Pashto error. It cannot access a host directory.

The [native producer](../../tests/matrix.py) and [WebAssembly comparison](../../tests/matrix.mjs) matched 173 catalog diagnostic spans and 62 paired programs locally. The pairs cover eight ownership cases in both forms, eleven diagnostics with repairs, two mixed-script rejections, twelve batches with 240 integer pairs, nine arithmetic faults and an emoji-prefixed fault. Compiler diagnostics include byte ranges, text and suggestions. Runtime faults compare the code, line, column and output up to the fault. A native absolute path ends in the practice path. Runtime trace formatting is host-specific.

Chromium verified all 173 call identities, the 59 host refusals, the keyboard and emulated Pixel 5 paths, and the anonymous download test. The mobile driver initially sent no text event after a reset dialog. The regression test now presses Home before committing the two-line input and checks that both lines reached the editor. Worker memory stayed at 6,750,208 bytes at runs 10 and 180. Next verify offline rollback, storage failures and native replay of exports.

## Recovery and export checkpoint

Chromium 156 tested the [staged bundle](../../tests/practice_offline.py) with 52 assets, including the eleven-page guide. An interrupted update left the old copy intact. A second open tab blocked activation. With networking disabled the project survived reload, rollback and return to the new version. Removing the prior execution worker blocked a damaged rollback. A staging rehearsal initially exposed a variable collision between guide and practice paths. The corrected [stager](../../scripts/pages.py) rejects a changed catalog, guide, worker, service worker or WebAssembly file before copying. [Offline instructions](../../docs/development.md#keep-a-copy-for-offline-work) cover first install, recovery and the limits of browser storage.

[Storage denial](../../tests/practice_access.py) left the project runnable and downloadable. [Import tests](../../tests/playground.py) cover invalid ZIPs, invalid text, aggregate size, preview cancellation and separate projects for stale edits. One-file imports now check the destination project and total byte size before changing any files.

The [local workbook run](../../tests/course_browser.py) covered all 13 lessons. The [native workbook replay](../../tests/course_native.py) passed 26 starter and solution checks including SQLite and a loopback HTTP exchange. The edited register returned 100 on each side. All [15 browser exercise exports](../../tests/practice_exports.py) passed native replay. Hosted cross-engine confirmations follow.

## Worker limits and cross-engine checkpoint

At 32f4e27 [Safari](https://github.com/hassanraza-ai/jaba/actions/runs/53270016271), [Ubuntu](https://github.com/hassanraza-ai/jaba/actions/runs/53270016305) and [documentation](https://github.com/hassanraza-ai/jaba/actions/runs/53270016161) passed. The [browser matrix](https://github.com/hassanraza-ai/jaba/actions/runs/53270016193) passed storage denial, cache recovery, three engines and both touch profiles, and replayed 15 Chromium exports. Firefox reported J2012 after the driver tried to replace multiple lines in the register exercise. Keep the workbook gate open for a verified edit and rerun.

A direct request with 33 files or 65,537 bytes of input ran despite the documented limits in the editor. The [engine](../../playground/engine/src/lib.rs) now checks those limits before parsing. [Regression cases](../../tests/practice.mjs) accept 32 files and 65,536 bytes, reject malformed or oversized requests with J6501, then run another program successfully. All 62 paired comparisons and 173 catalog spans passed locally after the fix.

## Register edit checkpoint

Firefox 153 on Linux reproduced the hosted J2012 after the test driver replaced a 13-line register with a blank line. [The workbook test](../../tests/course_browser.py) now selects the text, sends a plain-text paste event to the editor and waits for an exact match in the saved project before running. A focused Firefox replay passed the expected 80, the edited 100 and the native replay of the exported ZIP. The full matrix still needs confirmation. Each engine reports independently even if another fails.
