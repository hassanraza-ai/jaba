# Q2 · Native compiler optimization

[Runtime measurements](runtime.md) · [Coordination](../to-1.0.md) · [Independent review](../reliability-review.md)

Base 3775fc0. Improve the generated C for ordinary Jaba programs. Preserve the public language, ownership checks, ABI, cancellation points, debugger, diagnostics and checked arithmetic. Preserve a baseline mode for comparisons.

- [x] Profile release arithmetic, collection, parse, task and school requests with validated answers. Identify avoidable work and measure the cost of building the program.
- [x] Implement a bounded optimization. Keep cleanup on returns, faults and cancellation. Compare generated code and end-to-end behavior against the baseline including overflow and nested calls.
- [x] Measure repeated paired runs, memory, instruction counts and build cost. Drop any unsafe change. Report regressions, raw data and host limits separately.
- [x] Run workspace, sanitizer, native, browser and desktop checks on the integrated changes.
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

## Follow-up on scalar copies

After verifying both operands have the same scalar type, emit a copy of the payload and reconstruct the known tag. This avoids a 16-byte reload following two separate 8-byte stores. The change leaves stack use, checked operations, result guards, heap ownership and cancellation points alone. The [snapshot test](../../crates/codegen/src/slots.rs) checks this lowering along with the debugger fallback.

**Method.** Use the [paired and profiling commands](../../benchmarks/README.md#isolate-a-native-compiler-change) with 3775fc0 and the updated compiler. Ubuntu 24.04 x86-64, Rust 1.88.0, Clang 18.1.3, Valgrind 3.22.0, four Jaba workers, a shared machine exposing five logical CPUs and a four-CPU quota. The [profile](payload-profile.json) and three 300-round runs ([one](payload-pair-1.json), [two](payload-pair-2.json), [three](payload-pair-3.json)) plus a [600-round reverse run](payload-reverse.json) have matching runtime and executable hashes for each side. In every reverse file the new compiler is “before”. Reorient the data, concatenate the 1,500 observations per workload per compiler, then take the median and nearest-rank p95. Times include pipe overhead. Instructions include startup and ten identical requests per process.

| Workload | Instruction change | Previous median / p95 (µs) | Updated median / p95 (µs) | Median change |
| --- | ---: | ---: | ---: | ---: |
| Integer loop | −73.7% | 274.14 / 641.16 | 132.11 / 366.97 | −51.8% |
| Unicode text | −0.3% | 75.60 / 210.82 | 76.51 / 200.44 | +1.2% |
| Array | −31.2% | 181.93 / 468.42 | 207.51 / 592.23 | +14.1% |
| Parse file | −17.6% | 675.90 / 1573.02 | 684.83 / 1891.15 | +1.3% |
| Four tasks | −70.1% | 1162.69 / 3796.58 | 782.87 / 3121.02 | −32.7% |
| School report | −10.8% | 503.57 / 1185.65 | 462.72 / 1009.19 | −8.1% |

The integer, task and school medians improved in all four runs. The reverse run measured array and parse medians 75.1% and 61.0% higher even though both fell in each forward run. Keep these regressions visible and repeat with constrained CPU placement. No reliable text gain.

Six builds per compiler after warmup gave medians of 1.886 and 1.595 seconds. Generated C fell from 67,578 to 48,562 bytes and the executable from 5,724,256 to 5,691,280 bytes. Peak RSS across the four pairs ranged from 5,504 to 6,040 KiB previously and 5,508 to 5,812 KiB after the change. RSS increased in the three forward runs by 100, 4 and 164 KiB and decreased by 228 KiB in reverse. Memcheck counted 109,429 allocations and 14,282,285 bytes on each side across 60 mixed requests. Both ended with zero errors, no lost blocks and two reachable blocks totaling 9,216 bytes. These observations do not establish a memory saving.

### CPU placement counterchecks

Run the paired command with 600 rounds under `taskset -c 1` ([reverse](payload-cpu-1-reverse.json), [forward](payload-cpu-1-forward.json)) and `taskset -c 0-3` ([reverse](payload-cpu-0-3-reverse.json), [forward](payload-cpu-0-3-forward.json)). Both programs and the runner share the indicated affinity. The worker setting stays at four. Verified the compiler, runtime and executable hashes against the profile. The one-CPU runs deliberately restrict parallelism.

| Workload | CPU 1 median change, reverse / forward | CPUs 0–3 median change, reverse / forward |
| --- | ---: | ---: |
| Integer loop | −60.4% / −61.0% | −51.6% / −53.1% |
| Unicode text | +1.6% / +0.7% | +2.8% / +6.7% |
| Array | −15.8% / −13.4% | −11.9% / −13.1% |
| Parse file | −14.4% / −13.2% | −13.1% / −15.7% |
| Four tasks | −49.9% / −48.5% | −30.7% / −37.0% |
| School report | −9.7% / −6.4% | −10.1% / −8.6% |

The large reverse-run array and parsing regressions did not recur under either CPU restriction. Their cause remains unresolved. Text medians increased in all four restricted runs. Text p95 rose 4.9% in the four-CPU forward run and fell in the other three. School p95 rose 3.4% in that forward run and fell in the other three. Array p95 rose 0.1% in the one-CPU reverse run. Peak RSS moved by −264, +84, +24 and +152 KiB in table order. Retain the arithmetic improvement and remeasure Unicode latency, array and parsing variance, school tails and memory on a quiet dedicated host before a freeze. These timings cover specific requests on one machine.

The revised copy path passed formatting, strict Clippy, workspace and fallback codegen tests. Repeated the 200 native executions, 110 memory checks, sanitizer pairs, unexpected handle checks, differential comparisons, schedules, interop, precision and REPL tests successfully.

## Integrated checks at bae6de2

All five jobs passed on [bae6de2f466f269c833ed7ed1cb1166db99a2857](https://github.com/hassanraza-ai/jaba/commit/bae6de2f466f269c833ed7ed1cb1166db99a2857). This is a development checkpoint. The broader [release rehearsal](verification.md) remains attached to its own revision.

| Job | Evidence |
| --- | --- |
| [Ubuntu 24.04](https://github.com/hassanraza-ai/jaba/actions/runs/53070556658/job/164336810684) | Compiler and native suite, 200 executions, 110 memory checks, debugger breakpoints, locals, stepping and termination |
| [Windows 2025](https://github.com/hassanraza-ai/jaba/actions/runs/53070556628/job/164336810905) and [macOS 15 Intel](https://github.com/hassanraza-ai/jaba/actions/runs/53070556628/job/164336810639) | Desktop, language server, both native build modes and Rust tests |
| [Browser](https://github.com/hassanraza-ai/jaba/actions/runs/53070556767/job/164336810908) | WebAssembly arithmetic pairs and nine faults, Chromium practice and offline checks |
| [Extracted Ubuntu package](https://github.com/hassanraza-ai/jaba/actions/runs/53070569880/job/164336859257) | Archive digest and binary comparisons, mutation, safety, schedules, interop, differential and benchmark runs |

The package job printed the following SHA-256 values. Its temporary unsigned archive was discarded. Distinguish a fresh reviewer build by its own hashes.

- Compiler `6320aafbdba7e80d89010df6f5903290da3b0d6c159c582105e7abf15b6e869c`
- Runtime `8e621a73dde70335b8667cb49bcdb52a347e17ba136e0176d295fcdbb7754de3`

On this separate Intel Xeon 6975P-C runner, the [30-sample language comparison](payload-host.json) measured 63.53 µs median for Jaba's integer loop and 66.86 µs for C. At p95 Jaba took 96.67 µs and C took 81.29 µs. The array median was 88.01 µs in Jaba and 8.21 µs in C. School reporting took 320.32 µs and 57.21 µs respectively. No general speed parity follows from one loop. Reproduce the table with `python3 benchmarks/table.py plan/quality/payload-host.json`. Next profile indexed collection access and record construction, retaining bounds, cancellation and ownership checks.

## Independent review handoff

Claim S1.0.3 on the [board](../to-1.0.md) in a separate checkout. Pin bae6de2f466f269c833ed7ed1cb1166db99a2857 and any subsequent changes, record host and package identities and write findings in a separate review file. Follow the [boundary checklist](../reliability-review.md#boundary-review-for-the-next-verifier). For the delta from 3775fc0, trace these cases in particular.

1. Verify scalar producers on supplied and default paths, nested faults, wrong-tag results, early returns and snapshots. Check that no owner can be overwritten or skipped by the shorter cleanup scan.
2. Trace single-use reads into all four added consumers, including an aliased input and an error. Verify that the original survives until the consumer returns.
3. Trace borrowed worker arguments, cancellation on the back edge, task group shutdown and foreign allocation and release through an actual extracted package. Record exclusions and any remaining risks. Route fixes through fresh claims.

The author’s tests do not complete independent review or human acceptance.
