# P5 · Browser and native compatibility results

[Acceptance checklist](05-browser.md) · [Using practice](../../docs/development.md#will-this-program-run-here) · [Offline recovery](../../docs/development.md#keep-a-copy-for-offline-work) · [P4 library coverage](p4-results.md)

## How to interpret a result

**Check** resolves imports and types. Expand **Library calls** to see each file, line and column. Select the location to jump there or follow the call name to its example. Locations come from checked instructions, so a comment or a local module with a similar name does not imply a library dependency. This view also covers branches that have not executed.

| Classification | Operations | Expected behavior |
| --- | ---: | --- |
| Shared | 105 | The tested cases produce the same output in practice and installed Jaba within the sandbox limits. |
| Browser adaptation | 9 | Six operations use a private file list for one run. Input comes from the Input tab, arguments are empty and the platform is `browser-wasm32`. |
| Native only | 59 | Executing any of these calls in practice stops with J6502. Use the catalog to check host requirements before exporting and running locally. |
| Unavailable on both | 0 catalog entries | No placeholder operation is advertised. Unsupported facilities outside these 173 entries can still require native tools. |

An HTTP example that expects a command argument takes its missing-address branch in practice. Its listener is never opened. The SQLite exercise reaches J6502. [The workbook replay](../../tests/course_native.py) checks HTTP on a private loopback port and SQLite with a fresh local database. Neither service is exposed to browser code.

## What the tests compare

- The [native producer](../../tests/matrix.py) captures output and diagnostics for the [WebAssembly comparison](../../tests/matrix.mjs). All 173 library signature rejections agree on code, start and end byte offsets, line and column. A further 62 comparisons cover accepted and rejected ownership pairs, diagnostics and repairs, mixed digits and emoji, and arithmetic. These include 240 deterministic integer cases in 12 batches with seed 80402. Runtime fault checks compare output before the stop, error code and source position. Native paths have a project prefix and native stack traces have their own formatting.
- [Practice checks](../../tests/practice.mjs) cover 100 language fixtures, all 15 exercise solutions and worker boundaries. A 32-file project and 65,536-byte input pass. One more file or byte returns J6501. The [memory test](../../tests/wasm-memory.mjs) measured 6,750,208 bytes at both run 10 and run 180 locally. It also sends an oversized request followed by a valid one. The [UI tests](../../tests/playground.py) cover Stop, subsequent runs, virtual files, the size budget, malformed imports, cancellation, conflicting edits in two tabs and recovery. [The privacy check](../../tests/native_privacy.py) verifies the draft and ZIP stay local.
- [Access checks](../../tests/practice_access.py) compare worker call identities against all catalog rows. They exercise Pashto, Roman completion, keyboard navigation, source order and emulated touch. With storage denied the editor reports an unsaved draft, exports the source and runs it three times. [Course checks](../../tests/course_browser.py) alternate 390 and 1280 pixel exercise views and check the workbook at 320, 400, 768 and 1280 pixels. They download every starter and solution and verify the files against the build.
- The [export replay](../../tests/practice_exports.py) checks the exact filenames and bytes for each exercise before running it with native Jaba in an isolated project. The register exercise starts with a diagnostic, then prints 80 after repair and 100 after a data edit. Its ZIP is reimported, reopened and run natively. The Firefox failure at 32f4e27 came from an empty multiline test edit. The rerun uses a plain-text paste and checks saved source and data before execution.

## Hosted acceptance

On 2027-01-02 the [browser workflow at 63da1d8](https://github.com/hassanraza-ai/jaba/actions/runs/53299603728) passed with Playwright 1.56.0 on Ubuntu 24.04. Chromium 158.0.8127.88, Firefox 142.0.1 and WebKit 26.0 each ran all 15 practice exercises and 13 workbook lessons. Each engine exported 15 projects for native replay and a separate edited register that produced 100. The exact saved-file check resolved the earlier [Firefox failure](https://github.com/hassanraza-ai/jaba/actions/runs/53299403754). The same workflow verified keyboard navigation, two emulated touch profiles, blocked storage, repeated runs and the Chromium service-worker lifecycle.

[Ubuntu conformance](https://github.com/hassanraza-ai/jaba/actions/runs/53299603668) also passed at 63da1d8, including 110 memory checks and 233 portable library assertions. An earlier [Safari 27.2 smoke test](https://github.com/hassanraza-ai/jaba/actions/runs/53270016271) at 32f4e27 passed the default lesson, language switch, Check, Roman input, token order and draft restore on a hosted Mac. That narrower test predates the final worker limits. The three-engine workbook results above are separate.

## Local run

The browser engine source is `6e480e4`. The workbook driver is `63da1d8`. The native compiler and static runtime have the [same local identities as P4](p4-results.md#build-record). The native environment was Ubuntu 24.04.5 x86-64, AMD EPYC 9V74, Clang 18.1.3 and Python 3.12.3. The WebAssembly build used Debian 13 x86-64, Rust 1.88.0, Node 24.22.3, Python 3.12.14 and MkDocs 1.6.1. Local Playwright was 1.62.0. WebKit used temporary Debian libraries outside the checkout. The local runner checked those libraries with the system dynamic loader because they were outside the default search path.

| Local engine | Practice exports replayed natively | Workbook lessons | Register after export | Input profiles |
| --- | ---: | ---: | ---: | --- |
| Chromium 156.0.8078.79 | 15 | 13 | 100 | Keyboard and emulated Pixel 5 |
| Firefox 153.0 | 15 | 13 | 100 | Keyboard |
| WebKit 26.5 | 15 | 13 | 100 | Keyboard and emulated iPhone 13 |

All 45 exercise ZIPs and three edited register ZIPs were also compared by member name and content digest. Every project matched across the three browsers. The ZIP containers can have different timestamps.

## Offline bundle

[Generation](../../scripts/practice_offline.py) pins the service worker template and every asset, including the execution worker, WebAssembly, catalog, 26 workbook ZIPs and all eleven guide pages. The local 52-asset build has the following identities. The first twelve characters of the version appear in the footer. A second clean guide build and practice rebuild matched all five file hashes below. The stager also rejected a changed outer guide page without modifying the previous staged copy.

| Item | SHA-256 |
| --- | --- |
| Bundle version | `c96fb1ead7c45a819792827aef0da1decb036f70740bbd91376f70d9ece28766` |
| Service worker | `1cdb5ab5435dbe0e15ec0a4617c26ce204e0972ac04ef390601d3bd7f543ede2` |
| Execution worker | `3ffe2ea93a80e0cd0e92de235542440e7a4cdb698327d1262e897a905893ff8c` |
| WebAssembly | `7dd08bb29d7e5a6c54b5a54202c7ed97a54966662ab3878eb022269b07afd276` |
| Catalog JSON | `2a2deba95a16a2536d4b990211e5cd35832e5c9d1c45a90e483c1672e910f8fc` |
| Guide library page | `08ca55992ae64d9f42e6bb4afd35530c532470e8b6d7dcf7c88179ab402098d5` |

[The staged rehearsal](../../tests/practice_offline.py) starts with a clean browser profile. It rejects a mixed build, edits a saved project with the network disconnected, interrupts a download, blocks an update while another tab is open and switches between two complete versions offline. The guide changes with the selected version. Removing the previous execution worker blocks rollback. Clearing the offline copy preserves the project and an unrelated cache. A separate disconnected Chromium register replay produced 100 after ZIP import, reload and native execution.

Recovery needs two verified P5 copies and sufficient browser storage. Pre-P5 installations lack a rollback record. Browser eviction can remove the backup, so export important projects. The staged checks do not publish or inspect the live site.

## Reproduce

Use the [native build requirements](../../.github/workflows/ci.yml) and [browser environment](../../.github/workflows/playground.yml), including the pinned guide dependencies, npm packages and installed browser engines. Run from the repository root in a fresh checkout with the guide and Playwright commands available.

```sh
cargo build --workspace --release --locked --offline
scripts/playground.sh
node tests/practice.mjs
node tests/matrix.mjs
python3 tests/practice_offline.py
python3 tests/playground.py dist/lesson.jaba
python3 tests/native_privacy.py
PRACTICE_ENGINES=chromium,firefox,webkit python3 tests/practice_access.py
python3 tests/course_native.py target/release/jaba
for engine in chromium firefox webkit; do
  PRACTICE_ENGINE="$engine" python3 tests/course_browser.py "dist/$engine.zip"
  python3 tests/course_native.py target/release/jaba "dist/$engine.zip"
  python3 tests/practice_exports.py target/release/jaba "dist/$engine"
done
```

## Limits

The touch profiles emulate a Pixel 5 and iPhone 13. They cannot establish physical-device behavior, IME usability or learner comprehension. Real-device signoff, participant testing and independent safety review remain pending. The source changes do not authorize package publication, a Pages deployment or a change to the public beta.
