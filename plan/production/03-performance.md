# P3 · Performance and memory

[Roadmap](README.md) · [Earlier measurements](../quality/runtime.md) · [Benchmark protocol](../../benchmarks/README.md)

**Developed internally for v0.14.** Keep the checked append optimization at [e93cf11](https://github.com/hassanraza-ai/jaba/commit/e93cf1118d0e81d1b6ea0fa3fcd076daada82273). It removes one temporary owner per eligible append. The speed result applies to the measured array loop. The beta 2 release and Pages are unchanged.

[All tables and raw data](p3-results.md) · [Method, hashes, P1 retests and rollback](p3-method.md)

## Acceptance

- [x] Freeze machine, CPU allocation, flags, tool versions, compiler and runtime hashes, worker count, input data and expected output. Separate process launch, compilation, linking and runtime.
- [x] Measure integer loops, Unicode text, arrays, parsing, four tasks and the school register. Add library and P6 application workloads as they become available. Record wall time, peak RSS, allocations or slot counts, binary size and throughput.
- [x] Use warmups, alternating before/after runs and at least 30 measured samples per case. Repeat on a second run and report median, p95 and spread with raw samples. Compare equivalent optimized programs and disclose host differences.
- [x] Profile one bottleneck, isolate one change and compare to the pinned baseline. Reject a wrong answer, missing diagnostic, leak or lost cancellation even on a faster path. Investigate repeatable tail or memory regressions before retaining the change.
- [x] Retain only reproducible wins with a regression case and a rollback commit or switch. Publish a comparison table, limitations and the exact P1 retest results.

## Decision

Two campaigns per kit used 30 alternating build and launch pairs and 300 pairs per warm case. All responses matched the independently calculated answers. One Lite run showed a slower array median. Retain that observation alongside the controls. Six additional process pairs per kit and four single-CPU comparisons per kit distinguish the array result from broad swings in the other timings.

| 1,024-element array | Lite | Complete |
| --- | --- | --- |
| Median change in runs 1 and 2 | −27.9%, +3.4% | −27.8%, −9.6% |
| Fresh process pairs with a lower median | 6 of 6 | 5 of 6 |
| Same CPU median, pooled | 101.5 → 81.6 µs | 100.4 → 80.7 µs |
| Same CPU p95, pooled | 207.4 → 172.9 µs | 202.9 → 158.3 µs |
| Instructions under Callgrind | −19.7% | −20.2% |
| Program size | 5,695,400 → 5,695,552 bytes | 4,071,928 → 4,072,248 bytes |
| Interactive register size | 772,144 → 772,216 bytes | 830,592 → 830,784 bytes |

The same-CPU array median fell 18.9–20.7% across all eight comparisons. Slot allocations fell from 2,065 to 1,041. The school report saved 256 slots, but its wall time varied. Neither result establishes a general speedup. Carry the [library](04-library.md) cases and future [P6 applications](06-applications.md) forward as their workloads become available.

## Costs and limits

* Complete's median peak RSS for arrays rose 164 and 140 KiB in the two runs. In a separate [resident memory check](p3-results.md#resident-pages-after-ten-replies), executable mappings grew from 780 to 844 KiB. This difference was stable at 1, 10, 100 and 1,000 replies on all four CPUs. Anonymous pages were stable from reply 10 through 1,000. This explains part of the peak difference. The exact cause of the remainder is unresolved. Both builds requested identical allocator bytes per profiled case. No peak memory saving is claimed.
* The Unicode case took 0.4–0.8 µs longer at the pooled same-CPU median. Its p95 rose by 4.0 µs on Lite and 11.6 µs on Complete, even though the request does not use array append. Instruction counts differed by at most 14 over ten requests. Complete's same-CPU startup median increased by 45.5 µs. Keep these costs visible at P11.
* Lite build p95 rose 11.9% and 7.6%. Neither individual compile nor link p95 consistently rose, and build medians moved in opposite directions. Complete's check p95 spike did not recur in the fresh-process comparison. Some task and school tails varied substantially. There is no reliable build, task or school latency gain here. Repeat on dedicated hardware before setting release budgets.
* Both kits passed the applicable maintainer checks. The [forced failure](../../tests/append_fault.py) verified the original diagnostic and zero live slots on both paths. Build with `JABA_NO_SLOT_OPT=1` to roll back slot optimizations. For an isolated rollback restore the compiler and runtime from before e93cf11 together. Independent review and participant testing remain pending.
