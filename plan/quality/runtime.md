# Q2 · Runtime safety and performance

[Quality index](README.md) · [Reliability review](../reliability-review.md) · [Comparison procedure](../../benchmarks/README.md)

Preserve rejection of invalid moves, deterministic cleanup, overflow and bounds checks, cancellation, typed failures and foreign buffer ownership. The prior 256-pupil request measured 312.19 µs median for Jaba and 42.36 µs for C on one worker. Separate input, construction, reporting, runtime calls and process costs before drawing conclusions.

- [x] Establish a repeatable same-host comparison with warmups, alternating order, at least 30 requests per case, median and p95. Require the exact result for every request. Record compiler and runtime digests. Include text, arithmetic, arrays, file parsing and tasks alongside school.
- [ ] Local checks passed, matrix pending. Identify a concrete cost in the school path. Add a focused regression, measure one small change against the unchanged baseline and revert an unsuccessful experiment. Run formatting, strict Clippy, workspace and native tests. For shared code include browser and desktop checks.
- [ ] Review packaged evidence for memory, mutation, scheduling, sanitizer and interop suites together. Log failures with seed and smallest reproducer. Verify cleanup after cancellation, rejected output and partial construction.
- [ ] A separate reviewer traces ownership transfer, worker shutdown and foreign allocation and release on the chosen source and packages. Preserve unresolved risks and scope exclusions. Automated tests cannot sign this off.

Keep benchmark data by machine and source. Repeat noisy comparisons. A faster median with a repeatable tail or memory regression requires review. A crash, wrong result, leak or lost check cancels the change.

### Experiment 1 · Splitting the register

At 6391323, the [paired runner](../../benchmarks/paired.py) compared the unchanged Ubuntu build with an experiment replacing the boxed split iterator with generic grapheme, single-character and substring iterators. The release builds used Rust 1.88, Clang 18, four task workers and the same machine. Run `python3 benchmarks/paired.py BEFORE/bin/jaba AFTER/bin/jaba --rounds 200 --samples new.json` with matching runtime libraries. The runner alternates order each round after four warmups. It checks every reply and records raw nanoseconds and peak process KiB. Use trusted, stationary builds.

School medians in µs were [527.54 to 506.58](split-1.json), [527.98 to 519.38](split-2.json) and [494.57 to 498.58](split-3.json). The 95th percentile rose in the last two runs. Dropped the experiment. Kept regression tests for empty, trailing, repeated, Pashto, grapheme and substring delimiters. The benchmark includes pipes and scheduling on a shared host. Do not compare absolute times with the earlier GitHub machine.

**Correction.** The initial revert at 5b00d4b accidentally dropped the original iterator binding. The next local runtime build caught E0425 at library.rs:96. Restored the complete original function from 6391323, checked that the only remaining diff in that file was the new test and reran formatting and the runtime unit suite. All six tests passed in the working tree including the second experiment.

### Experiment 2 · Checked results without a temporary vector

Against 56e1bfb, the [variant constructor](../../crates/runtime/src/input.rs) now moves zero or one field directly into shared storage. The school workload parses two checked integers per pupil. The [same fixture generator](../../benchmarks/run.py) and ten `5000` requests per release build yielded ten exact `198 34 24 10234` reports under each of Valgrind Memcheck and Callgrind. Allocation counts fell from 51,256 to 46,095 and total bytes from 4,660,374 to 4,495,222. Memcheck reported zero errors and zero definitely lost bytes for both. Callgrind counted 47,211,411 versus 45,793,366 instructions. The payload test checks release of the owned string reference and the empty variant.

The [first](variant-1.json), [second](variant-2.json) and [third](variant-3.json) 300-round runs gave school medians of 474.66 to 475.61, 434.51 to 454.99 and 483.43 to 450.95 µs. File parsing medians improved all three times. Task p95 increased all three times. In a [600-round countercheck](reverse.json) on CPUs 0–3 with the arguments deliberately reversed, **before is the new build**. Task p95 went from 3,050.17 to 2,929.50 µs and school from 992.11 to 926.44 µs. Peak process KiB was lower with the new build in all four comparisons. Retain the allocation reduction. Claim no consistent speedup. Recheck task tails under controlled load before a freeze.

Local Ubuntu 24.04 x86-64 checks passed formatting, strict Clippy, 67 workspace tests, 22 file and terminal outcome executions and ten foreign memory checks in both-mode interop testing. The matrix and independent review remain separate.
