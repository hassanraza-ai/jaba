# P4 · Standard library verification

[Acceptance checklist](04-library.md) · [Find a call](../../docs/library.md) · [Signature table](../spec-v1/library.md) · [Migration](10-compatibility.md#p4-input-compatibility)

## What a student can try

Run `jaba kitabtoon awsat` to find `احصايه.اوسط`. In the generated guide or practice catalog, search for `average`, `اوسط` or `awsat`. The [school marksheet](../../examples/marksheet/src/main.jaba) includes zero, averages three marks and prints `۲۰۲۴-۰۲-۲۹ — اوسط ۵۰.۰`. The empty class takes the error branch. The [receipt](../../examples/receipt/src/main.jaba) reads a CSV row through JSON, prints `قلم — ۲۴.۵` and catches mixed digits in a price. Check the full [marksheet output](../../examples/marksheet/expected.txt) and [receipt output](../../examples/receipt/expected.txt) including both error paths.

## Scope

| Operation class | Count | What ran |
| --- | ---: | --- |
| Shared | 105 | Same program and expected output on all four native targets and three browser engines |
| Adapted in practice | 9 | Six flat file operations, platform name, arguments and supplied input. Each browser run uses private temporary files |
| Native only | 59 | Ubuntu integration tests and boundary probes. Practice refuses each call with J6502 |
| Total | 173 | 31 importable modules, 118 checked results. Eight operations depend on optional devices, fonts or a display |

The [compiler declarations](../../crates/catalog/src/lib.rs) determine the inventory. [Generation](../../scripts/catalog_matrix.py) joins [contracts](../../scripts/library_contracts.py), [descriptions](../../scripts/library_purpose.txt), input hints and cases. It produces `dist/playground/catalog.json`, `catalog.html` and `words.txt`. Each JSON example link is a fragment relative to the HTML catalog. The [guide hook](../../scripts/guide.py) embeds identical contracts with local examples. The entries show **verified** targets. Other hosts may implement native-only calls, but this matrix makes no general claim for them.

## How the checks work

- [Resolution](../../tests/library_contract.py) compares every generated signature and Roman member hint with terminal output. All 173 calls reject five arguments with J2008 and suggest their own signature. [Practice parity](../../tests/matrix.mjs) checks diagnostic codes and spans. The [language server test](../../crates/jaba/src/server/assistance.rs) checks both module and member suggestions.
- [Portable cases](../../scripts/library_cases.py) check the ordinary and boundary behavior of each of 114 calls. The 233 expected lines include four lesson lines and an extra file removal. Cases cover invalid UTF-8, split characters, Pashto digits, an empty class, empty collections, overflowing sums, invalid dates and absent files. For zero-argument calls, vary the environment, result check or inferred collection type. The [worker test](../../tests/practice_access.py) checks the same outputs, the catalog, the hint file and all 59 native refusals.
- [Native cases](../../tests/library_native_cases.py) type-check the displayed call fragments without invoking their side effects. They run 59 boundary probes in default and release builds and check that arithmetic still works. [The fixture map](../../scripts/library_native.py) ties each operation to its integration suite. A fragment that needs a peer, test clock, input file, database or display uses the setup in that suite. A rejected signature alone cannot establish runtime success.
- In a one-time local check, removing each operation in turn before enrichment failed all 173 times. Removing each associated fixture separately also failed all 173 times. Both generated pages had one destination for every example link. Closing the pipe before `kitabtoon` wrote anything returned 0. An unmatched query returned 1 and a write to a full output device returned 2.
- [Systems](../../tests/systems.py) includes the empty directory error and recovery with `"."`. [Interrupted replacement](../../crates/runtime/src/systems.rs) preserves the old file after a partial write. Direct writes and appends can leave partial output. [Storage](../../tests/storage.py), [the register](../../tests/roster_storage.py) and [classroom](../../tests/classroom.py) exercise CSV, JSON, SQLite version, rollback, reopening and loopback HTTP. [Network](../../tests/network.py) checks timeouts, cancellation and port reuse.
- Tasks, channels, locks and foreign calls are language or runtime facilities outside the 173 entries. [Tasks](../../tests/tasks.py), [channels](../../tests/channels.py), [locks](../../tests/locks.py) and [schedules](../../tests/schedules.py) covered joins, faults, timeouts and cancellation. Seed 80703 ran 12 schedules with 65 results repeated 16 times per mode. [Quality tests](../../tests/quality.py) replayed property seed 77. [C and Rust](../../tests/interop.py) covered ten memory checks including eight rejected foreign results. [Python](../../tests/python_bridge.py) covered worker failures and 200 import rounds.

## Reproduce from source

Start at the repository root. The [Ubuntu workflow](../../.github/workflows/ci.yml) lists the native packages and the [browser workflow](../../.github/workflows/playground.yml) pins the browser setup. With dependencies fetched, the guide environment active and the three Playwright browsers available, run the following commands.

```sh
mkdocs build --strict
scripts/check.sh
scripts/devices.sh
scripts/playground.sh
node tests/matrix.mjs
python3 tests/spec_contract.py target/release/jaba --matrix
PRACTICE_ENGINES=chromium,firefox,webkit python3 tests/practice_access.py
python3 tests/practice_offline.py
python3 tests/guide_browser.py dist/site
```

For the inventory alone, run `python3 scripts/catalog_matrix.py` and open `dist/playground/catalog.html`. Building the offline guide embeds the same search in `dist/site/library.html`. From a project directory run `jaba wachalawa` to try a lesson.

## Build record

The runtime revision is `d9fccaa`, the generated catalog and guide revision is `74a2da0`, and `ad65e7f` adds native snippet and rendered guide tests. All are source builds. The CLI still reports 0.6.0. The local native run used Ubuntu 24.04.5 x86-64 on AMD EPYC 9V74, Rust 1.88.0, Clang 18.1.3, Python 3.12.3 and Valgrind 3.22.0. The guide and browser checks used Debian 13 x86-64, Rust 1.88.0, Python 3.12.14, MkDocs 1.6.1, Node 24.22.3, Playwright 1.62.0 and Chromium 156.0.8078.79. Locally the parity harness ran its native producer in the Ubuntu container and the WebAssembly consumer on Debian. Hosted CI runs the original harness on one machine.

| Local build output | SHA-256 |
| --- | --- |
| Compiler | `44c213e44452a8057653373f1ac70ff39e46d62e58e63e0d75309ad1ac852272` |
| Static runtime | `d2eded6e6724cae8ee6e3ccdf18e3bfc403803960b84886351045d478d99b405` |
| Practice WebAssembly | `de70bf0bf4debeab8eb2d039b98aa9195af149b54db6694364e95ab1a8247e04` |
| Catalog JSON | `b65ccb9c34490b8a6ea5de44621978a0eea0b99c62b99356c47eab87af964064` |

A local staging run of `python3 scripts/pages.py` preserved the HTML and JSON catalog bytes. `python3 tests/download_page.py` verified the six installer links and hashes. No files were deployed.

## Hosted evidence

The [runtime run](https://github.com/hassanraza-ai/jaba/actions/runs/53265375852) passed compiler and integration checks, 110 memory checks and two virtual-device passes. [Windows and macOS](https://github.com/hassanraza-ai/jaba/actions/runs/53265375804) and [browser engines](https://github.com/hassanraza-ai/jaba/actions/runs/53265375807) passed on the same runtime revision.

At 74a2da0 the [browser workflow](https://github.com/hassanraza-ai/jaba/actions/runs/53266239571) ran the complete operation cases and both lessons on Chromium 158.0.8127.88, Firefox 142.0.1 and WebKit 26.0. The [Ubuntu catalog run](https://github.com/hassanraza-ai/jaba/actions/runs/53266239575) passed both modes and the [Windows job](https://github.com/hassanraza-ai/jaba/actions/runs/53266247128/job/164956297373) passed 144 language-server exchanges, 173 signature checks and 233 portable assertions with Clang 20.1.8. The Pixel 5 and iPhone 13 checks used emulation. The [offline guide](https://github.com/hassanraza-ai/jaba/actions/runs/53266239555) passed with 11 pages. The local guide run resolved 275 references and 48 fragments.

The [final Ubuntu test revision](https://github.com/hassanraza-ai/jaba/actions/runs/53266507101) passed all 59 native snippet type checks, both sets of native boundary probes, both walkthrough outcomes, strict Clippy, 110 memory checks and virtual provider recovery. The [Apple Silicon runtime run](https://github.com/hassanraza-ai/jaba/actions/runs/53265375804/job/164953524764) used Apple Clang 17.0.0 and passed 173 signature rejections and 233 portable assertions. The compiler, runtime, portable cases and examples were unchanged from d9fccaa through ad65e7f.

The [desktop rerun](https://github.com/hassanraza-ai/jaba/actions/runs/53266247128) added an exact comparison between the generated inventory and the compiler signature string. Windows and [Intel Mac](https://github.com/hassanraza-ai/jaba/actions/runs/53266247128/job/164956297616) passed the full desktop workflow on their respective hosts. At the evidence cutoff the Apple Silicon rerun was queued. Its earlier passing run covers the same executable examples. The exact string comparison on that runner remains unconfirmed.

## Remaining limits

The [audio discovery test](../../crates/runtime/src/sound.rs) uses a temporary directory. The [provider suite](../../tests/devices.py) uses a virtual X display and dummy audio, then repeats with missing providers. [Media](../../tests/media.py) exercises missing fonts and the text fallback. Physical microphones, speakers, screens and touch devices remain unverified. Practice cannot use real host resources. Keep the native diagnostic until each capability has a safe browser contract under [P5](05-browser.md).

This evidence covers internal development. The independent safety review and participant testing remain pending. No release package, hosted playground or public guide was updated by P4.
