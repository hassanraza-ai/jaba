# P3 · Reproducing the native measurements

[Acceptance checklist](03-performance.md) · [Commands](../../benchmarks/README.md#p3-paired-measurements) · [P2 baseline](p2-hosts.md#ubuntu-rehearsal-at-1004769)

## What changed

An initial Lite profile used [the S4 fixture generator](../../benchmarks/run.py) and ten repetitions of the first request per fresh process. With Clang 18, C17 and `-O2`, Callgrind attributed 4,451,219 of 12,114,905 array instructions to `LocalKey::with` (36.74%). This routine also accounted for 19.82% of the parsing instructions and 24.31% of the school instructions. It covers several operations. Two exploratory variations, borrowing parent data for projections and changing heap initialization, failed to improve the array loop consistently. Neither was retained.

The generated loop showed that each append copied a handle into a new slot immediately before moving the result back to the root. [The compiler change](https://github.com/hassanraza-ai/jaba/commit/e93cf1118d0e81d1b6ea0fa3fcd076daada82273) removes this redundant handle only for an adjacent move. The [matcher](../../crates/codegen/src/slots.rs) requires the same array type, distinct root, item and temporary, and a move to the original root. A marker, jump target or different destination breaks adjacency. The debugger and unoptimized slot lowering preserve the original sequence.

The [runtime](../../crates/runtime/src/library.rs) still reads the element, checks the owner, performs copy-on-write, reserves capacity and appends. The [generated helper](../../crates/codegen/src/runtime.h) moves the root only after success. The ordinary assignment returns the handle from the temporary to the root. No additional cleanup edge, loop or suspension point is introduced. The browser uses the original copying interface.

**Rollback.** Rebuild the program with `JABA_NO_SLOT_OPT=1` and a fresh output path to bypass this and the earlier slot specializations. To restore just the prior implementation, revert the compiler and runtime changes in e93cf11 together, rebuild the workspace and rerun the P1 checks. The new fault injection and two-site benchmark intentionally check for the new path. Use the P2 compiler and runtime together when replaying the original baseline. Never mix the new native compiler with an old archive.

## Frozen inputs

The Linux development kits use the same P2 support files, notices, examples and drivers on each side. The candidate inventories substitute the two release binaries from e93cf11 and refresh their checksums, source revision and kit ID. The P2 baseline at 1004769 already includes the P1 corrections. The older published beta 2 archive is reference evidence for [P1](p1-results.md). No beta download was modified.

| SHA-256 | Before | After |
| --- | --- | --- |
| Compiler | `aef6f4e18a7307e7403606c786aff3787130325e2116d8dbbd8943e92098616c` | `441dfab11b5b6d5c29369509e7479e87cdc56c77bd9cb861f9b4b775c0430d07` |
| Runtime | `12e7dc555673f383ba172b80457a2435ec365a3f87038813303570464d315808` | `e3ca0450c8ce144b1d0aa79e61c0c097646c7edd3d419320cbbf9abd2a67f7fd` |
| Lite manifest | `576228299a635791f6f5507b5d3ddaff731d12af50b9c6cdc0db5683bf8a061b` | `2922b77b37de6d92d13898a693c30f0e772e8c44d9c4c445c933c42a3d3d340d` |
| Complete manifest | `8f3018c74a432f6cb142befe1a254a42b4adc1e2933b58ecd2d75ae35617e732` | `02c960eba5f7c11d4321648d42f6e626a55fa9a880ecd3016436ebb064fd7327` |

The Ubuntu 24.04.5 x86-64 container exposed an AMD EPYC 9V74. CPU affinity was 0–3, quota 400,000 µs per 100,000 µs, memory limit 16 GiB and `JABA_WORKERS=4`. Both sides used Rust 1.88.0 release artifacts, glibc 2.39, Python 3.12.3 and Valgrind 3.22.0. Lite used Clang 18.1.3 and GNU ld 2.42. Complete used Zig 0.14.1 with `cc -target x86_64-linux-gnu.2.39 -lunwind`. Both used C17, `-O2`, section collection, stripped debug data and the same system libraries. The JSON files pin exact flags, executable and fixture hashes and input/output hashes. Host caches were warm and virtual CPUs were shared. Results cannot predict performance on another computer.

## Why count slots separately

[Counting experiment](../../benchmarks/p3_slots.py) · [Raw counters](p3/slots.json)

The two captured C programs were linked with Clang against the same instrumented e93cf11 archive. Each request ran in a fresh process. Counts include input and output. The array case performed 1,024 appends. Slot allocations fell from 2,065 to 1,041 and copies from 2,055 to 1,031. The 256-pupil report performed 256 appends. Allocations fell from 5,660 to 5,404 and copies from 2,314 to 2,058. Each saved copy also saved exactly one release. Both ended at zero live slots. Peak live counts stayed at 9 and 21. A reusable slot is different from a system allocator call. The timing builds contain no counters.

## P1 replay on the changed compiler

These are maintainer checks. The independent S1.0.3 review and participant study remain open. Run each named Python script in `tests/` from the repository root with the full path to the matching kit's `bin/jaba` as first argument. Run each command once per driver unless restricted below. Scripts check both default and release builds where applicable.

| Scope | Tests and results |
| --- | --- |
| Source | `cargo fmt --all --check`, strict all-target Clippy, 71 locked offline workspace tests and a release build passed. The new tests cover the adjacency guard and the runtime's shared-array and fault paths. |
| Language and ownership | `catalog_cases.py` accepted a compatible project, rejected the incompatible minimum and recovered. `native.py --memory` passed eight ownership rejections, 200 native executions and 110 memory checks per kit. |
| Workers | `schedules.py` replayed seed 80703, 12 schedules and 65 results repeated 16 times per mode. `tasks.py`, `channels.py` and `locks.py` passed snapshot, timeout, cancellation, early join, faults, four task diagnostics, ten lock diagnostics, stress, 18 channel results repeated three times per mode, UDP cancellation and immediate port reuse. |
| Interoperability | `interop.py` passed C and Rust in both directions, including ten foreign memory checks and eight rejected provider results. `python_bridge.py` passed worker failures, exact values and 200 import rounds. |
| Lite instrumentation | `sanitizers.py` passed eight pairs, partial initialization, cancellation and the C adapter in each mode. ASan/UBSan instrumented generated C and the adapter, without the indirect-function check. They did not instrument the Rust archive. `append_fault.py` forced a failed append in four builds, verifying both entry points, the same Pashto J5007 at line 2 and zero main-thread slots. |
| Diagnostics and cleanup | `differential.py` passed seed 80402, 240 constant/runtime pairs, nine faults and six baseline/optimized comparisons per mode. Lite also released an injected unexpected owner. `audit_cleanup.py` passed 20 comparisons per kit, including an owned-element append followed by a bounds fault, cancellation and partial construction. Lite observed zero live main-thread slots. Complete used `--portable` with both scripts because it pins Zig and cannot use the Clang interposition wrapper. |

[Desktop conformance](https://github.com/hassanraza-ai/jaba/actions/runs/53241264667) passed at e93cf11 on Windows 2025 x64 and macOS 15 Intel. [Browser sandbox](https://github.com/hassanraza-ai/jaba/actions/runs/53241264643) also passed at this revision. This is source coverage. No Apple Silicon timing or fresh desktop installer result is claimed. P11 must repeat the applicable checks against the actual release artifacts.

[Ubuntu preview conformance](https://github.com/hassanraza-ai/jaba/actions/runs/53241264805) passed at e93cf11, including native tests, debugger, virtual GTK and SDL devices and local candidate inspection. The [second Ubuntu run](https://github.com/hassanraza-ai/jaba/actions/runs/53241724599) passed with the forced append failure included in the native suite at f9862a3.
