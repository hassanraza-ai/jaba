# Jaba quality, maturity and production readiness

[Development board and live claims](../to-1.0.md) · [Vision](../vision.md) · [Current release decision](../release-review.md) · [Published v0.6.0](../v0.6.md)

A learner should be able to write a useful Pakistani Pashto program on a Latin keyboard, understand an error, correct it, run it offline and move the same project to a native computer without losing work. A maintainer should be able to identify exactly which compiler ran it and recover the previous installation. Use the existing school register and a second business example to test this promise.

## Work order

This cycle consolidates the [v0.7–1.0 work](../to-1.0.md). Version numbers there describe milestones. A checked item here means its specified development evidence exists. Release acceptance is separate. Keep the default language, vocabulary, ownership rules, ABI and file formats compatible. Defer new syntax, backend replacement, public services and general framework expansion until measured use justifies them.

| Module | Development checkpoint | Remaining acceptance |
| --- | --- | --- |
| [Q1 · Build identity](identity.md) | Offline identity developed | Verify actual selected packages |
| [Q2 · Runtime safety and performance](runtime.md) | Allocation reduction and packaged checks passed | Independent review of shipped code |
| [Q3 · Pashto authoring and diagnostics](authoring.md) | CLI, LSP and browser passed | Real devices and consented observations pending |
| [Q4 · Application maturity](applications.md) | Shop and register passed | Repeat on frozen packages |
| [Q5 · One revision across platforms](verification.md) | [Eleven jobs passed on da1f3c1](matrix-da1f3c1.json) | Candidate selection and system-package comparison |
| [Q6 · Release and recovery](decision.md) | Development assessment complete, publication on hold | Owner decisions, independent checks and explicit approval |

Run Q1 first. Q2, Q3 and Q4 can proceed in separate scopes. Use Q5 to review one integrated development revision. Reassess Q6 after every material fix. At a freeze, accept only fixes with a regression case, record the new SHA and repeat relevant checks. Rerun the entire declared matrix before recommending that exact build.

## Working agreement

Use [AGENTS.md](../../AGENTS.md) and one shared claim table. Take a scope before editing. Leave the independent runtime reviewer free to record findings against a pinned revision. Use only verified `hassanraza-ai` as login, author and committer. Each module records host, commands or CI links, source revision, results, limitations and next step. Preserve previous results. Distinguish missing, running, failed, passed, deferred and externally blocked checks.

Stop release review for crashes, memory errors, silent wrong answers, data loss, broken rollback, unexplained package changes or claims without reproducible evidence. Preserve a minimal example with synthetic data. Fix correctness before speed. Investigate any repeatable slowdown on the same machine. An older passing run explains history only. See [owner decisions](../owner-review.md) and [participant hold](../editor-study.md). No participant outreach, licensing, signing, releases or Pages changes are part of this cycle.
