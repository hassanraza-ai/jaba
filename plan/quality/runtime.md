# Q2 · Runtime safety and performance

[Quality index](README.md) · [Reliability review](../reliability-review.md) · [Comparison procedure](../../benchmarks/README.md)

Preserve rejection of invalid moves, deterministic cleanup, overflow and bounds checks, cancellation, typed failures and foreign buffer ownership. The prior 256-pupil request measured 312.19 µs median for Jaba and 42.36 µs for C on one worker. Separate input, construction, reporting, runtime calls and process costs before drawing conclusions.

- [ ] In progress. Establish a repeatable same-host comparison with warmups, alternating order, at least 30 requests per case, median and p95. Require the exact result for every request. Record compiler and runtime digests. Include text, arithmetic, arrays, file parsing and tasks alongside school.
- [ ] Identify a concrete cost in the school path. Add a focused regression, measure one small change against the unchanged baseline and revert an unsuccessful experiment. Run formatting, strict Clippy, workspace and native tests. For shared code include browser and desktop checks.
- [ ] Review packaged evidence for memory, mutation, scheduling, sanitizer and interop suites together. Log failures with seed and smallest reproducer. Verify cleanup after cancellation, rejected output and partial construction.
- [ ] A separate reviewer traces ownership transfer, worker shutdown and foreign allocation and release on the chosen source and packages. Preserve unresolved risks and scope exclusions. Automated tests cannot sign this off.

Keep benchmark data by machine and source. Repeat noisy comparisons. A faster median with a repeatable tail or memory regression requires review. A crash, wrong result, leak or lost check cancels the change.
