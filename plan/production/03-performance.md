# P3 · Performance and memory

[Roadmap](README.md) · [Earlier measurements](../quality/runtime.md) · [Benchmark protocol](../../benchmarks/README.md)

**In progress for v0.14.** Start with the P1 compiler and each P2 configuration. Profile the workloads where users wait, including cold builds and recurring classroom requests.

- [ ] Freeze machine, CPU allocation, flags, tool versions, compiler and runtime hashes, worker count, input data and expected output. Separate process launch, compilation, linking and runtime.
- [ ] Measure integer loops, Unicode text, arrays, parsing, four tasks and the school register. Add library and P6 application workloads as they become available. Record wall time, peak RSS, allocations or slot counts, binary size and throughput.
- [ ] Use warmups, alternating before/after runs and at least 30 measured samples per case. Repeat on a second run and report median, p95 and spread with raw samples. Compare equivalent optimized programs and disclose host differences.
- [ ] Profile one bottleneck, isolate one change and compare to the pinned baseline. Reject a wrong answer, missing diagnostic, leak or lost cancellation even on a faster path. Investigate repeatable tail or memory regressions before retaining the change.
- [ ] Retain only reproducible wins with a regression case and a rollback commit or switch. Publish a comparison table, limitations and the exact P1 retest results.
