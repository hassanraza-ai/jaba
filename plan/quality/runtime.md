# Q2 · Runtime safety and performance

[Quality index](README.md) · [Reliability review](../reliability-review.md) · [Comparison procedure](../../benchmarks/README.md)

Preserve rejection of invalid moves, deterministic cleanup, overflow and bounds checks, cancellation, typed failures and foreign buffer ownership. The prior 256-pupil request measured 312.19 µs median for Jaba and 42.36 µs for C on one worker. Separate input, construction, reporting, runtime calls and process costs before drawing conclusions.

- [ ] In progress. Establish a repeatable same-host comparison with warmups, alternating order, at least 30 requests per case, median and p95. Require the exact result for every request. Record compiler and runtime digests. Include text, arithmetic, arrays, file parsing and tasks alongside school.
- [ ] Identify a concrete cost in the school path. Add a focused regression, measure one small change against the unchanged baseline and revert an unsuccessful experiment. Run formatting, strict Clippy, workspace and native tests. For shared code include browser and desktop checks.
- [ ] Review packaged evidence for memory, mutation, scheduling, sanitizer and interop suites together. Log failures with seed and smallest reproducer. Verify cleanup after cancellation, rejected output and partial construction.
- [ ] A separate reviewer traces ownership transfer, worker shutdown and foreign allocation and release on the chosen source and packages. Preserve unresolved risks and scope exclusions. Automated tests cannot sign this off.

Keep benchmark data by machine and source. Repeat noisy comparisons. A faster median with a repeatable tail or memory regression requires review. A crash, wrong result, leak or lost check cancels the change.

### Experiment 1 · Splitting the register

At 6391323, the [paired runner](../../benchmarks/paired.py) compared the unchanged Ubuntu build with an experiment replacing the boxed split iterator with generic grapheme, single-character and substring iterators. The release builds used Rust 1.88, Clang 18, four task workers and the same machine. Run `python3 benchmarks/paired.py BEFORE/bin/jaba AFTER/bin/jaba --rounds 200 --samples new.json` with matching runtime libraries. The runner alternates order each round after four warmups. It checks every reply and records raw nanoseconds and peak process KiB. Use trusted, stationary builds.

School medians in µs were [527.54 to 506.58](split-1.json), [527.98 to 519.38](split-2.json) and [494.57 to 498.58](split-3.json). The 95th percentile rose in the last two runs. Dropped the experiment. Kept regression tests for empty, trailing, repeated, Pashto, grapheme and substring delimiters. The benchmark includes pipes and scheduling on a shared host. Do not compare absolute times with the earlier GitHub machine.

**Correction.** The initial revert at 5b00d4b accidentally dropped the original iterator binding. The next local runtime build caught E0425 at library.rs:96. Restored the complete original function from 6391323, checked that the only remaining diff in that file was the new test and reran formatting and the runtime unit suite. All six tests passed in the working tree including the second experiment.
