# Packaged reliability review

[Candidate checklist](v1.0.md) · [Runtime audit](runtime-audit.md) · [Ownership invariants](ownership-checks.md) · [Benchmark method](../benchmarks/README.md)

## What this rehearsal can establish

The [Ubuntu job](../.github/workflows/reliability.yml) builds the strict guide, runs the mutation test in the workspace and produces an unsigned development archive. [The review script](../scripts/reliability.sh) checks its digest, extracts it into a fresh directory and compares the installed compiler and runtime byte for byte with the release-mode outputs. The archive reports 0.6.0. Use the Git revision and BUILD.txt to differentiate it from the public 0.6.0 release. No artifact from this check is published.

The regular project tests use the extracted binary and runtime. The invalidation fixture requires both files side by side and therefore uses temporary copies of that same pair. For the counter comparison only, the script pairs a second copy of the compiler with a separately compiled runtime with slot metrics enabled. The original archive stays unchanged.

## Boundary review for the next verifier

These are maintainer-side checks. A second reviewer still needs to examine the selected source, record their scope and disposition and review any differences from the tested revision.

| Boundary | Source observation | Check and remaining limit |
| --- | --- | --- |
| Ownership | [Runtime slots](../crates/runtime/src/lib.rs) store heap values per thread. The drop path takes the occupied slot before returning its ID to the free list. | Trace partial construction and cancellation through generated cleanup. [Sanitizer cases](../tests/sanitizers.py) instrument generated C and a sample adapter. Rust, third-party libraries and indirect function type checks are outside this instrumentation. |
| Worker lifetime | [Group cleanup](../crates/runtime/src/tasks.rs) sends termination messages and joins workers. [Lease release](../crates/runtime/src/tasks/locks.rs) clears the held flag on the active lease. [Channel transfer](../crates/runtime/src/tasks/channel.rs) checks cancellation before locking and removes queued items before reporting a closed empty channel. | Inspect worker-owned argument lifetimes and suspension points. Reproduce delays, early exits, timeouts, lock faults and cancellation with [coordinated schedules](../tests/schedules.py). Finite schedules leave possible interleavings untested. |
| Foreign data | [Native calls](../crates/runtime/src/bridge.rs) hold encoded arguments in a drop guard, resolve the matching release symbol before invocation and return the output to its provider after validation. | Inspect allocations, deallocation and library lifetime on each return path. [Interop](../tests/interop.py) checks both directions and rejected provider results. [Python](../tests/python_bridge.py) exercises deadlines and bad results. Native libraries remain trusted inputs. |
| Browser | [Worker boundary](../playground/engine/src/lib.rs) caps the input before reading bytes and serializes the response into reusable storage. Callers must copy it before reuse. | [Repeated calls](../tests/wasm-memory.mjs) measure the instance and exercise malformed input. Memory measurements are separate from evidence for native code. |

## Decision rule

Stop a release recommendation for any reproducible crash, incorrect result, lost user data, unexplained critical failure or unresolved package mismatch. Save the smallest failing program or command, its environment and expected result. Link the fix and rerun on the chosen artifact. Compare the open issue tracker with the handoffs in [the board](to-1.0.md) and review CI failures individually. An empty issue list alone cannot establish reliability.

## Ubuntu results at 8f816e0

[Packaged review on Ubuntu 24.04 x86-64](https://github.com/hassanraza-ai/jaba/actions/runs/53010632264/job/164139287674) passed. The unsigned archive SHA-256 was `8d4d6e3d6bdd25e947e1fcd5b28136a6196e3fc58a8c250ba56e6cf8b059d67b`. This is the local review archive built by scripts/package.sh. The [Ubuntu installer rehearsal](candidate.md) uses a different kit layout and source revision.

* The workspace mutation test passed. The extracted compiler passed 32 numbered rules, 110 native memory checks, ten foreign memory checks including eight rejected results, 200 Python import rounds and eight sanitizer pairs plus partial initialization, cancellation and C adapter cases in debug and release.
* Seed 80703 exercised 12 schedules with 65 results repeated 16 times per mode. Seed 80402 passed 240 constant and runtime comparisons and nine faults per mode. Session invalidation passed 28 requests against clean comparisons.
* [Slot data](slots-8f816e0.json) on 256 pupils recorded 288,395 allocations before optimization and 255,584 after it. Both finished with zero live values. Median elapsed time was 25.12 ms and 23.43 ms respectively over 30 samples. Maximum RSS was 2,832 and 2,840 KiB.
* [Raw requests](requests-8f816e0.json) cover 30 measured rounds of six workloads in five languages. All 900 responses agreed with the reference. Jaba's school median and 95th percentile were 312.19 and 331.45 microseconds. The C implementation measured 42.36 and 52.79 microseconds. The median Jaba rebuild was 804.49 ms. This shared AMD EPYC host used Rust 1.88.0 for Jaba, Rust 1.100.1 for the comparison program outside the pinned workspace, Clang 18.1.3, Go 1.26.11 and Python 3.12.3. Different machines and toolchains limit comparisons with earlier measurements. Regenerate the table with `python3 benchmarks/table.py plan/requests-8f816e0.json`.
* [Browser at 2129976](https://github.com/hassanraza-ai/jaba/actions/runs/53011058503/job/164140712171) reported 6,750,208 bytes at both calls 10 and 180. Its later offline activation assertion failed. See [the browser checklist](v0.11.md) for follow-up.

No open GitHub issues appeared in the 2026-12-31 review. This test pass leaves the independent review requirement open.
