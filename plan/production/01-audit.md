# P1 · Compiler safety and correctness

[Roadmap](README.md) · [Review boundaries](../reliability-review.md) · [Optimization handoff](../quality/optimization.md#independent-review-handoff) · [S1.0.3](../v1.0.md)

**In progress.** P1.1–P1.7 are complete for beta 2. Each kit passed the checks applicable to its host. An independent reviewer must assess the source paths and findings separately.

## Evidence required

- [x] P1.1 · Pin the release tag, artifact hash, manifest, compiler and runtime. Verify the extracted files and native probe before execution.
- [x] P1.2 · Reproduce the beta project compatibility error. Restore valid project fixtures, prove an unsupported version still fails and test a normal development compiler as a control.
- [x] P1.3 · Compare debug and release output, diagnostics, fault locations and termination on the packaged compiler. Exercise optimized and baseline cleanup, partial construction, default arguments, aliased reads, invalid moves and slot reuse.
- [x] P1.4 · Replay acknowledged worker schedules, channel closure, cancellation, timeouts, lock release and early returns. Bound every run and check worker-owned argument cleanup.
- [x] P1.5 · Check C, Rust and Python providers, invalid outputs and release paths. Record which memory tools instrument generated code, runtime and adapters.
- [x] P1.6 · Keep a regression for each finding and a repeatable package replay with an explicit summary. Compare available source, browser and other host evidence without extrapolating Linux memory results.
- [x] P1.7 · Repeat the affected cases on each release host, including real Windows and Mac kits. Document limits, sanitizer gaps and any unresolved defects.
- [ ] P1.8 · A separate reviewer claims S1.0.3, traces ownership, worker and foreign boundaries and records their own conclusions for the pinned artifact. Resolve blocking findings and obtain independent retest. Leave this open until that review exists.

## Results

[Maintainer findings and source trace](p1-results.md) record the package identities, J6005 fixture fix, 11 passing Linux suites, five on each desktop host, development controls and tooling limits. No release files changed. Rechecking the final candidate remains mandatory at [P11](11-candidate.md).

## Package replay

Use Python 3.12 on the target OS, Clang, Rust 1.88 and the native SDK. Ubuntu 24.04 also needs Valgrind, Clang 18, libasan8 and libubsan1. Download the matching [beta 2 archive](../public-beta.md#beta-2-checksums) and use a trusted checkout of this audit. Supply the portable ZIP on Windows or the matching PKG on macOS. The [runner](../../scripts/audit_beta.py) checks the package against the catalog, extracts a private copy, verifies the pinned manifest and source through the checkout's inventory tool, then probes native linking. It never installs a package or runs installer hooks.

```sh
python3 -B scripts/audit_beta.py jaba-0.12.0-beta.2-linux-x86_64.tar.gz
```

[Desktop replay](../../.github/workflows/p1.yml) checks the downloaded Windows x64, Intel Mac and Apple Silicon Mac kits. It runs the catalog regression, portable cleanup assertions, desktop interoperability and worker cases, differential comparisons and native examples. The Ubuntu run additionally observes main-thread live values and covers the Linux-specific memory tools and worker stress cases.

## Handoff

Use a separate checkout and a separate findings document. Start at the [optimization delta](../quality/optimization.md#independent-review-handoff) and compare bae6de2 through the tag, then compare the proposed release. For each boundary record the source locations, ownership before and after the operation, cleanup on every exit, the actual matched package case, residual uncertainty and disposition. A new defect needs a minimal test, scoped fix and separate verification. The owner has deferred participant testing.
