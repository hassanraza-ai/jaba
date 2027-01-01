# P1 · Compiler safety and correctness

[Roadmap](README.md) · [Review boundaries](../reliability-review.md) · [Optimization handoff](../quality/optimization.md#independent-review-handoff) · [S1.0.3](../v1.0.md)

**In progress.** Establish the first baseline on the published Ubuntu x86-64 beta 2 archive. Keep a separate record for any rebuilt compiler. The maintainer runs tests, traces behavior and prepares fixes. A future independent reviewer must assess the paths and dispositions separately.

## Evidence required

- [x] P1.1 · Pin the release tag, artifact hash, manifest, compiler and runtime. Verify the extracted files and native probe before execution.
- [x] P1.2 · Reproduce the beta project compatibility error. Restore valid project fixtures, prove an unsupported version still fails and test a normal development compiler as a control.
- [ ] P1.3 · Compare debug and release output, diagnostics, fault locations and termination on the packaged compiler. Exercise optimized and baseline cleanup, partial construction, default arguments, aliased reads, invalid moves and slot reuse.
- [ ] P1.4 · Replay acknowledged worker schedules, channel closure, cancellation, timeouts, lock release and early returns. Bound every run and check worker-owned argument cleanup.
- [ ] P1.5 · Check C, Rust and Python providers, invalid outputs and release paths. Record which memory tools instrument generated code, runtime and adapters.
- [ ] P1.6 · Keep a regression for each finding and a repeatable package replay with an explicit summary. Compare available source, browser and other host evidence without extrapolating Linux memory results.
- [ ] P1.7 · Repeat the affected cases on each release host, including real Windows and Mac kits. Document limits, sanitizer gaps and any unresolved defects. Recheck the final candidate at P11.
- [ ] P1.8 · A separate reviewer claims S1.0.3, traces ownership, worker and foreign boundaries and records their own conclusions for the pinned artifact. Resolve blocking findings and obtain independent retest. Leave this open until that review exists.

## First observations

The beta 2 tag points to `210029e3da1d9adea93f1e02e375c856d1be454a`. Verified the [archive digest](../../scripts/beta-downloads.json), extracted kit inventory and `halat --native --json` on Ubuntu 24.04 x86-64 with Clang 18.1.3. Compiler and server reported 0.12.0-beta.2. The first schedule, task, channel and lock runs failed with J6005 before compilation. The common project fixture copied the distribution label into the project minimum compiler field. The [fixture](../../tests/catalog_cases.py) now specifies the supported 0.6.0 minimum. A regression checks acceptance, J6005 rejection of 99.0.0 and recovery in the same project. It passed on the published beta and a fresh offline 0.6.0 development build. The four suites and the [kit test](../../tests/kit.py) passed on the Linux beta. Compiler version checks and release files are unchanged.

## Handoff

Use a separate checkout and a separate findings document. Start at the [optimization delta](../quality/optimization.md#independent-review-handoff) and compare bae6de2 through the tag, then compare the proposed release. For each boundary record the source locations, ownership before and after the operation, cleanup on every exit, the actual matched package case, residual uncertainty and disposition. A new defect needs a minimal test, scoped fix and separate verification. The owner has deferred participant testing. No additional agent is running.

## Cleanup checkpoint

The [exit regression](../../tests/audit_cleanup.py) passed 16 executions on a rebuilt development compiler. Four programs exercise a borrowed argument shared by both split inputs, invalid numeric text, a fault during tuple construction and a parent fault after acknowledgment by a worker. Each runs in default and release modes with slot optimization enabled and disabled. The Ubuntu test intercepts the final main-thread live count on success and on failure, requires zero and uses Valgrind for the cancellation case. The portable assertions compare output, diagnostics and exit status on other hosts. Record results for extracted packages separately.

## Package replay

Use Python 3.12 on the target OS, Clang, Rust 1.88 and the native SDK. Ubuntu 24.04 also needs Valgrind, Clang 18, libasan8 and libubsan1. Download the matching [beta 2 archive](../public-beta.md#beta-2-checksums) and use a trusted checkout of this audit. Supply the portable ZIP on Windows or the matching PKG on macOS. The [runner](../../scripts/audit_beta.py) extracts a private copy, checks the package against the catalog, verifies the pinned manifest and source through the checkout's inventory tool, then probes native linking. It never installs a package or runs installer hooks.

```sh
python3 -B scripts/audit_beta.py jaba-0.12.0-beta.2-linux-x86_64.tar.gz
```

[Desktop replay](../../.github/workflows/p1.yml) checks the downloaded Windows x64, Intel Mac and Apple Silicon Mac kits. It runs the catalog regression, portable cleanup assertions, desktop interoperability and worker cases, differential comparisons and native examples. The Ubuntu run additionally observes main-thread live values and covers the Linux-specific memory tools and worker stress cases. A queued run is pending until the relevant job finishes.
