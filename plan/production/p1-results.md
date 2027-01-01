# P1 · Maintainer findings for beta 2

[Checklist and replay instructions](01-audit.md) · [Source at the tag](https://github.com/hassanraza-ai/jaba/tree/210029e3da1d9adea93f1e02e375c856d1be454a) · [Published downloads](../public-beta.md#beta-2-checksums)

**One test setup defect fixed.** All four published native kits passed their P1 suites. No additional compiler or runtime defect surfaced in these cases. These results describe particular executions. Independent review is still required.

## What ran

The source is `210029e3da1d9adea93f1e02e375c856d1be454a`. I used the published Linux x86-64 tarball in an Ubuntu 24.04 container on AMD EPYC 9V74 with Python 3.12.3, Clang 18.1.3, Valgrind 3.22.0 and Rust 1.88.0. All 416 kit files matched the manifest. The compiler and language server reported 0.12.0-beta.2 and the native link probe passed. A wrong download stopped before extraction. SHA-256 identifies the bytes checked against the catalog. The beta is unsigned.

| Component | SHA-256 |
| --- | --- |
| Linux tarball | `3554dff1fbdfb0c3260e5f3cd6481fb2783d6541107823a8dc419ef0b6cb7ff1` |
| Manifest | `7e923c976988afeb470208421e62d5c06ad143361ab6736240aaaf608e9d2bc3` |
| Compiler | `d0d09a6ab1eda9a7b9cbb54a90d4c416e78d3154e4af53a4c858a7fd1dbd06e3` |
| Runtime | `8e621a73dde70335b8667cb49bcdb52a347e17ba136e0176d295fcdbb7754de3` |

**P1-F1 · Fixed in [0dc4114](https://github.com/hassanraza-ai/jaba/commit/0dc41141d37d59a8ff19a10f7f447a5eaa800fbb).** Before the fix, running `python3 tests/schedules.py "$kit/bin/jaba"` against the extracted package stopped at J6005. Tasks, channels and locks failed the same way. The catalog fixture wrote the CLI distribution label into the minimum compiler field. The project requires a numeric version. Keep the fixture at 0.6.0, reject 99.0.0 and check the same project again after restoring the minimum. The [regression](../../tests/catalog_cases.py) passed on both beta 2 and a development compiler built with `cargo build --release --workspace --locked --offline`. The [kit test](../../tests/kit.py) now exercises it from a disposable copy. The separate development build also passed the 16 exit checks. No compiler or package change was required.

## Ubuntu replay

All 11 suites passed. The final cross-platform runner produced the same Ubuntu results as the initial Linux replay. The linked files contain the exact programs and expected diagnostics.

| Boundary | Observed result |
| --- | --- |
| [Projects](../../tests/catalog_cases.py) and [native](../../tests/native.py) | Valid project, rejected minimum and recovery. Eight paired ownership rejections including invalid moves at branch joins and loop back edges. 100 programs in each of two build modes, 110 Valgrind checks in total. |
| [Arithmetic and fault paths](../../tests/differential.py) | Seed 80402. Each mode passed 240 constant/runtime pairs, nine faults and six baseline/optimized comparisons. Returning an owning handle where a scalar was expected still produced J5009 and released the handle. |
| [Cleanup](../../tests/audit_cleanup.py) | Four programs × two build modes × two slot settings. All 16 agreed on output, diagnostics and exit status. The main thread reported zero live handles once per run. All four worker cancellation variants also ran under Valgrind. |
| [Schedules](../../tests/schedules.py) and [tasks](../../tests/tasks.py) | Seed 80703. Twelve acknowledged schedules with 65 results repeated 16 times per mode. Snapshots, nested work, early return, fault and timeout passed with 1, 2 and 4 workers. Four task diagnostics passed. |
| [Channels](../../tests/channels.py) and [locks](../../tests/locks.py) | 18 channel results repeated three times per mode. UDP port reuse after cancellation, lock stress, faults, cancellation and ten lock diagnostics passed. |
| [Native providers](../../tests/interop.py) and [Python](../../tests/python_bridge.py) | C and Rust calls in both directions in both modes. Ten foreign memory checks including eight rejected results with release markers. Python error, timeout, exact value and 200 import rounds passed. |
| [Sanitizers](../../tests/sanitizers.py) | Eight ownership pairs, partial initialization, cancellation and the C adapter passed in both modes. Clang ASan and UBSan instrumented generated C and the test adapter. The Rust archive was uninstrumented. The distribution runtime lacks the indirect function type check. |

## Source trace

Compared with [the optimization handoff](../quality/optimization.md#independent-review-handoff) at bae6de2, the tag adds native input reporting and exposes a digest helper in code generation. The runtime source and slot transformations are unchanged in that interval. The P1 changes through a087f00 leave the compiler and runtime sources unchanged.

1. [Frame and return paths](../../crates/codegen/src/lib.rs) allocate zeroed storage. Omitted parameters stay empty until default evaluation. Supplied scalars are checked, other values copied. The stable partition preserves relative order among possible owners. A mismatched producer must drop an unexpected owner before jumping to cleanup because the scalar suffix is excluded from the reverse scan. A return moves the result out before that scan. The faulting tuple case checks the earlier copy is released when the later lookup fails at line 2.
2. [Read forwarding](../../crates/codegen/src/slots.rs) counts references including branch and loan uses. It only forwards a borrowed temporary with one definition and one use to an adjacent permitted consumer. The aliased split reads the same text twice. Trim, lines and integer parsing must preserve the input on success and on rejected text. The separate move shortcut requires an immediate return of the destination or drop of the source. [Runtime slots](../../crates/runtime/src/lib.rs) return to the free list only when a value was present. Repeated loop assignments exercise reuse. The main-thread live count cannot certify all worker heaps.
3. [Worker lifetime](../../crates/runtime/src/tasks.rs) copies arguments into wire values before enqueueing. A failed send restores the active count. A worker reconstructs its own arguments, drops them and the returned value, then publishes completion. The parent frees its frame and ends the group, requesting cancellation and waiting for descendants. Loop back edges check cancellation. The new case receives 42 from the worker before the parent divides by zero. J5002 must point to line 16 and the process must terminate within its deadline.
4. [Native calls](../../crates/runtime/src/bridge.rs) guard encoded inputs with an argument destructor. Both symbols are resolved before calling the provider. Success, error and invalid result paths converge on the matching release while the library is loaded. Native providers must obey the ABI. [Python calls](../../crates/runtime/src/python.rs) use a separate process, bound the response read and attempt to kill and reap a timed-out worker. This does not isolate arbitrary provider behavior.

Valgrind observes the linked native programs, including executed runtime code. The native suite fails on definite, indirect and possible leaks. The foreign and worker checks fail on definite and indirect leaks. Neither finite schedules nor a clean memory run prove freedom from races or cover all allocation failures.

## Host evidence and limits

The original tag passed [package checks](https://github.com/hassanraza-ai/jaba/actions/runs/53119497727) and [browser tests](https://github.com/hassanraza-ai/jaba/actions/runs/53119486057), including offline practice. Browser execution uses a separate engine. The Linux memory results apply only to the native artifact above. The four archives matched [the published Pages tree](https://github.com/hassanraza-ai/jaba/tree/29b08a82a193351ab85978a77a198183c1ef4697/downloads/v0.12.0-beta.2) byte for byte. I checked their packaged manifests against the [four pinned hashes](../../scripts/audit_beta.py) and compared every listed file before counting host runs. Each desktop kit contained 414 matching files. This inventory check alone says nothing about execution.

The [desktop download replay](https://github.com/hassanraza-ai/jaba/actions/runs/53141677914) ran at [a087f00](https://github.com/hassanraza-ai/jaba/commit/a087f00e7d1caac060930fee15080c1be9301034) against the original Windows ZIP and both macOS PKG payloads. Each host passed the compatibility fix, 16 portable cleanup assertions, C, Rust and Python callers and providers, task, channel and lock examples, seed 80402 in both modes, eight ownership rejections and 200 native executions.

| Hosted runner | Native toolchain | Result |
| --- | --- | --- |
| [Windows Server 2025 x64](https://github.com/hassanraza-ai/jaba/actions/runs/53141677914/job/164560648125) | Clang 20.1.8, MSVC and SDK | 5 suites passed |
| [macOS 15.8.3 Intel](https://github.com/hassanraza-ai/jaba/actions/runs/53141677914/job/164560648195) | Apple Clang 17.0.0 | 5 suites passed |
| [macOS 15.8.3 Apple Silicon](https://github.com/hassanraza-ai/jaba/actions/runs/53141677914/job/164560647829) | Apple Clang 17.0.0 | 5 suites passed |

Counting one replay per kit gives 800 native executions and 64 cleanup checks across four hosts. The desktop assertions compare behavior and termination. Only Linux used the live-count interception, injected wrong-tag result, Valgrind and sanitizers. The replay extracted the payloads without running system installers. The [development build checks](https://github.com/hassanraza-ai/jaba/actions/runs/53141511355) are separate from these shipped-byte results.

Recheck any changed compiler, runtime or package at the candidate rehearsal. A separate reviewer should follow the [handoff](01-audit.md#handoff), challenge these conclusions and record their own evidence. Participant testing remains pending.
