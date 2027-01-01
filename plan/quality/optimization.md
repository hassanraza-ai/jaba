# Q2 · Native compiler optimization

[Runtime measurements](runtime.md) · [Coordination](../to-1.0.md) · [Independent review](../reliability-review.md)

Base 3775fc0. Improve the generated C for ordinary Jaba programs. Preserve the public language, ownership checks, ABI, cancellation points, debugger, diagnostics and checked arithmetic. Preserve a baseline mode for comparisons.

- [x] Profile release arithmetic, collection, parse, task and school requests with validated answers. Identify avoidable work and measure the cost of building the program.
- [x] Implement a bounded optimization. Keep cleanup on returns, faults and cancellation. Compare generated code and end-to-end behavior against the baseline including overflow and nested calls.
- [ ] In progress. Measure repeated paired runs, memory, instruction counts and build cost. Drop any unsafe change. Report regressions, raw data and host limits separately.
- [ ] In progress. Run workspace, sanitizer, native, browser and desktop checks on the integrated changes.
- [ ] Independent review remains separate. Trace generated cleanup and worker and foreign boundaries on the pinned revision. Record review findings in a separate file and coordinate fixes through the board. Do not treat these measurements as approval.

This cycle leaves publication on hold and participant testing pending.

## What changed

In a ten-request Callgrind profile of the [integer loop](../../benchmarks/work.jaba), 32,703,650 of 36,939,132 instructions ran in the generated arithmetic function. Every iteration performed generic slot replacement and checked even known literal copies for faults. The initial cold measurement took 2.49 seconds to build the six-workload executable. Repeated measurements below use fresh outputs and a warm toolchain.

- The [native emitter](../../crates/codegen/src/lib.rs) groups possible owners first in stable order. It keeps the existing heap frame, scratch arrays, reverse cleanup order among owners, task group shutdown and loop cancellation checks. Four exact types use the remaining slots. Integers, Booleans, characters and fixed-point decimals require no retain or release.
- Supplied scalar arguments must have the expected tag before copying. Omitted arguments still take the default path. The IR verifier checks literals, same-type reads and live inputs. Other scalar results have a tag guard. Faults keep the original source location and trace. An unexpected owned result is dropped immediately before unwinding. Clearing a scalar remains observable to REPL snapshots.
- [Integer operations](../../crates/codegen/src/slots.rs) use the existing checked calculator and direct integer equality. Decimal operations keep scaling. Adjacent single-use borrowed reads can also feed integer parsing, lines, trimming and splitting. These routines read inputs and return separate results.
- Debugger builds and `JABA_NO_SLOT_OPT=1` keep the old frame layout and generic lowering. The switch disables earlier slot optimizations too. Use the previous compiler to isolate this cycle.

## Local checks

Ubuntu 24.04 x86-64, Rust 1.88.0 and Clang 18.1.3. Formatting, strict workspace Clippy, workspace tests and the codegen tests with optimization disabled passed. The [differential suite](../../tests/differential.py) checks 240 integer expression pairs and nine faults per build mode. It now also compares plain and optimized slots in both modes on six programs, checking exact stdout, status and stderr through nested calls, overflow, division by zero, negative powers and bounds errors. On Linux a test double returns an owned text handle where a length is expected. The process must report J5009 on the original line and have zero live handles when unwinding finishes.

The native suite passed 200 executions and 110 Valgrind checks, including eight paired ownership rejections. The decimal oracle passed 700 comparisons. REPL rollback, task cancellation, channels, locks, 12 seeded schedules, C and Rust interop, containers, standard operations, typed outcomes and generated-C ASan/UBSan tests passed. The Rust archive is outside the sanitizer instrumentation. The instrumented full register run via `scripts/slots.sh` recorded 255,091 allocations and matching releases with optimizations enabled and 288,395 each with all slot optimizations disabled. Both ended with zero live handles. These counters cover more than the change since 3775fc0.

## First paired results at ce341d2

Against 3775fc0 with an identical archive, [instruction counts and build samples](native-profile.json) show 36.94 to 10.71 million instructions for ten integer requests. Memcheck reported no errors or lost bytes. Both processes retained 9,216 reachable bytes. The [first](native-pair-1.json), [second](native-pair-2.json) and [third](native-pair-3.json) 300-round runs and [reversed 600-round run](native-reverse.json) show lower parsing and school medians throughout. For the reverse file, “before” is ce341d2. Integer medians rose in three runs and array p95 rose in the three forward runs. The new integer loop still reloads whole tagged values after separate field writes. Investigate the copy path and repeat the comparisons before closing the cycle.

## Independent review handoff

Claim S1.0.3 on the [board](../to-1.0.md) in a separate checkout. Pin the integrated revision, record host and package identities and write findings in a separate review file. Follow the [boundary checklist](../reliability-review.md#boundary-review-for-the-next-verifier). For the delta from 3775fc0, trace these cases in particular.

1. Verify scalar producers on supplied and default paths, nested faults, wrong-tag results, early returns and snapshots. Check that no owner can be overwritten or skipped by the shorter cleanup scan.
2. Trace single-use reads into all four added consumers, including an aliased input and an error. Verify that the original survives until the consumer returns.
3. Trace borrowed worker arguments, cancellation on the back edge, task group shutdown and foreign allocation and release through an actual extracted package. Record exclusions and any remaining risks. Route fixes through fresh claims.

The author’s tests do not complete independent review or human acceptance.
