# P3 · Performance and memory

[Roadmap](README.md) · [Earlier measurements](../quality/runtime.md) · [Benchmark protocol](../../benchmarks/README.md)

**In progress for v0.14.** Start with the P1 compiler and each P2 configuration. Profile the workloads where users wait, including cold builds and recurring classroom requests.

- [x] Freeze machine, CPU allocation, flags, tool versions, compiler and runtime hashes, worker count, input data and expected output. Separate process launch, compilation, linking and runtime.
- [ ] Measure integer loops, Unicode text, arrays, parsing, four tasks and the school register. Add library and P6 application workloads as they become available. Record wall time, peak RSS, allocations or slot counts, binary size and throughput.
- [ ] Use warmups, alternating before/after runs and at least 30 measured samples per case. Repeat on a second run and report median, p95 and spread with raw samples. Compare equivalent optimized programs and disclose host differences.
- [ ] Profile one bottleneck, isolate one change and compare to the pinned baseline. Reject a wrong answer, missing diagnostic, leak or lost cancellation even on a faster path. Investigate repeatable tail or memory regressions before retaining the change.
- [ ] Retain only reproducible wins with a regression case and a rollback commit or switch. Publish a comparison table, limitations and the exact P1 retest results.

## First checkpoint

The [P2 Ubuntu inputs](p2-hosts.md#ubuntu-rehearsal-at-1004769) match the recorded manifests. Callgrind attributed 36.74% of the array run's instructions to a thread-local access routine. Inspection of the generated loop found an extra handle copied on every append and immediately moved back to the root. Two exploratory changes to parent lookup and heap initialization failed to improve the loop consistently and were discarded.

The candidate changes only an append followed by an immediate move into the same root. The runtime checks and mutates before transferring ownership. Failure retains the original owner for cleanup. A marker, intervening operation, different destination, copy or debugger keeps the original path. Build with `JABA_NO_SLOT_OPT=1` to disable all slot specializations. Keep the compiler and runtime together since optimized code calls a new private entry point.

Formatting, strict Clippy, 71 workspace tests and 20 cleanup comparisons passed. A 400-pair Lite pilot reduced the array median from 161 to 137 µs. Require two fresh comparisons per configuration and the P1 retests before acceptance.

## Harness checkpoint

The [paired runner](../../benchmarks/README.md#p3-paired-measurements) verified the two new sites at e93cf11, ran the eight workloads with both drivers and passed the candidate profiling dry run. The [forced append fault](../../tests/append_fault.py) compared four Linux Lite builds. Both lowerings reported J5007 at the same position and left zero main-thread slots. The full P1 replay and timed runs follow separately.


## Safety and measurement checkpoint

[Exact inputs, slot counters and P1 results](p3-method.md) are available. Both kits passed 200 native executions, 110 memory checks and 20 cleanup comparisons each. The 1,024-append loop saved 1,024 temporary handles. The 256-pupil report saved 256. Peak live slots did not change. The acceptance decision still needs the two timed comparisons on both kits.
