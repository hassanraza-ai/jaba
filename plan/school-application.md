# School register written in Jaba

[Board](to-1.0.md) · [School modules](../examples/school) · [CSV and database example](../examples/classroom)

Keep existing examples small and runnable. Build a separate application under examples with a manifest, reusable domain code, terminal entry point, deterministic tests and a walkthrough. Use fictional pupils and local files only. Names may repeat. A stable positive student number identifies a pupil. Never treat an absence as a zero.

| Step | User task | Acceptance |
| --- | --- | --- |
| S1 · Developed | Display a roster of typed pupils with present and absent variants | Print each student once in input order. Show a mark of 0 separately from absence. Reject a different record type mixed into the list. |
| S2 · Developed | Enrol, search and update marks and attendance | Reject a duplicate ID or marks outside 0–100 without changing the register. Handle missing IDs, duplicate names, 0, 100 and Pashto digits. Confirm a correction persists in the new state. |
| S3 · Developed | Produce a class report | Count present, absent and ungraded pupils separately. For marks 0 and 80 plus one absence, show two graded pupils and mean 40. Handle no marks without division. Test filtering, stable sorting and deterministic output. |
| S4 · v0.8 · Developed | Exercise large classes and interrupted work | Generate a fixed test set. Compare totals with a simple reference. Measure allocations, cleanup and timings. Preserve the last valid state on cancellation. |
| S5 · v0.9 · Developed | Hand another user a runnable school project | Create, build, test and run offline from a path with spaces and Pashto. Step into the report module and inspect a student. |
| S6 · v0.10 · Developed | Import CSV, save to SQLite, reopen and export reports | Validate before committing. Roll back a bad row. Reopen twice without duplicates. Test quoted commas and mixed-script names. Add a local read-only HTTP report with synthetic fixtures and no automatic network service. |
| S7 · v0.11 · Developed | Use the same lessons in a browser | Start with a virtual file, edit, diagnose, run, export and re-import. Compare the result with native execution. Explain provider-only steps. |
| S8 · v1.0 · Developed | Upgrade an earlier project | Run against a copy of an older dataset. Compare records and output, restore a backup and verify the old toolchain still opens it. |

Use program behavior to file small compiler or library regressions before changing the language. Keep persistence and presentation separate from calculations so the terminal, browser and optional GUI share one model.


## Progress

S1 passed in native debug and release, the project resolver and WebAssembly. Compare [four expected rows](../examples/roster/expected.txt) with the [source](../examples/roster/src/main.jaba). S2 and S3 prototypes exercised add, lookup, correction, ranking and the empty grade set. Integration tests are next.


S2 and S3 passed with [one shared session](../examples/roster/commands.txt) in [native projects](../tests/modules.py) and [WebAssembly](../tests/practice.mjs). The [expected transcript](../examples/roster/session.txt) covers duplicate names and IDs, lookup, invalid edits, marks 0 and 100, equal marks, withdrawals of marks, no graded pupils, two comma forms and both digit families. The initial mean is 40.0. A tie retains enrolment order. The final report has no numeric mean. Ubuntu passed 23 module checks and the interactive session under Valgrind. Edits are session-local until S6.

The v0.7 report now separates counting from printing. `حساب_راپور` returns the present, absent and ungraded counts followed by the mark sum. `راپور` unpacks all four once. The same native and browser session transcript still passes, including the no-marks branch.

The v0.7 [register](../examples/roster/README.md) takes a typed grade predicate in its ordering function. `ترتيب` keeps all graded pupils, `لوړې` keeps marks of 80 or higher and `ټيټې` keeps marks below 80. These are example filters, with no assumption about a school's pass mark. The shared session checks equal marks, zero, missing and absent marks, and an empty filtered class.

`لوړې،۹۰` now creates a filter with a captured threshold. The [shared commands](../examples/roster/commands.txt) exercise 90, 100 and 0 and reject 101 and −1. The [transcript](../examples/roster/session.txt) checks that the next report still averages 65.0. A filter changes the printed selection only.

The grade report now selects `حاضر(نمرې) که شرط(نمرې) نو` before falling through to a second branch for excluded marks. The unchanged transcript passes natively and in WebAssembly. A [standalone example](../examples/patterns.jaba) also shows the difference between an absent pupil, a missing entry and an actual zero.

S4 added in-memory groups of edits. In the [register](../examples/roster/README.md#try-a-group-of-corrections), `پيل` snapshots the current class, `منل` accepts changes and `لغوه` restores it. These are input commands, not reserved language words. A second start cannot overwrite the snapshot. The [shared transcript](../examples/roster/session.txt) includes rollback, keeping an accepted zero, an enrolment removed on cancellation, and unmatched commands. Session exit still discards all in-memory data. Crash recovery and storage are S6 work.

The [S4 generator](../tests/slot_metrics.py) creates a deterministic class of 256 pupils including the original four. The independent reference counted 198 graded, 34 absent, 24 ungraded and a sum of 10,234 with mean 51.69. The executable matched both reports, every restored row after an interrupted group, and all 198 rows sorted stably by grade. The invalid mark 101 left the group usable. The [timings and counts](slots-school.json) include the full command stream and reports. Both versions left zero live slots on the main thread. See [R8.5](v0.8.md) for measurement scope.

S5 uses [a two-module handoff](../examples/handoff) for a fictional student and an additional zero-mark fixture. The [installed package walkthrough](../docs/development.md#first-session-with-an-installed-development-kit) checks copying, locked offline builds, tests and inspecting a student inside the report. The larger roster remains the application for S6. Package results are recorded for six formats in [v0.9](v0.9.md#installed-first-sessions).

S6 adds a [native storage project](../examples/roster/storage) using the same three states as the interactive class. The [integration test](../tests/roster_storage.py) imports a quoted CSV, exercises identical names and mixed scripts, reopens twice, exports a deterministic JSON report and explicitly requests a one-shot loopback preview. A trigger interrupts the second row to test rollback after a real change. The interactive session itself remains in memory. [Ubuntu at 43ef099](https://github.com/hassanraza-ai/jaba/actions/runs/52969782211/job/164002629505) passed the compiled storage example in debug and release. Reopening preserved four distinct IDs, zero and null marks, and mean 40. The later guide check in that run failed independently. Follow the subsequent router work under B10.3.

S8 passed on Ubuntu 24.04 with the original public v0.6 kit and a release-mode development build. The [rehearsal](../tests/classroom_upgrade.py) first exposed a stale build receipt in a copied directory. The clean copy now excludes both generated executable and receipt. The [upgrade tool](../scripts/classroom_upgrade.py) previewed four explicit IDs, preserved zero and a quoted comma, and rejected invalid maps, missing marks, unexpected tables, overwrites and a mismatched report. Two imports matched every row. A separately rebuilt v0.6 classroom recovered Hassan’s mark from the restored database with his input omitted. The old and new classroom endpoints agreed and the original and backup bytes stayed intact. See [instructions and limits](compatibility.md#school-upgrade-rehearsal).

S7 passed in [workbook lesson 10](../course/README.md#rehearse-s7). A fresh Chromium profile imported the virtual marks file, followed J1001 to the misspelling, repaired it and reported 80. Adding a third mark changed the total to 100. The browser test verified the exported source and data bytes, re-imported the project under another name and reloaded. The [native replay](../tests/course_native.py) compiled that exact ZIP and printed 100. The SQLite and HTTP provider exercises stay native.
