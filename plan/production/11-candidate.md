# P11 · Release candidate rehearsal

[Roadmap](README.md) · [Candidate evidence](../candidate.md) · [Release checklist](../v1.0.md)

**Planned for v1.0-rc.1.** Require a P10 draft and recorded outcomes for P1–P9. Select one source revision. Record every artifact, builder, dependency inventory, compiler and runtime hash, platform, scope and supported feature.

- [ ] Build twice from clean roots and compare artifacts. Explain path, toolchain or timestamp differences. Store the hashes of the exact bytes proposed for users, including any signing step.
- [ ] Have a separate reviewer obtain the candidate and repeat the P1 audit. Rehearse installation from a clean machine, including SDK setup, login, native project, editor connection, failed update, rollback and removal. Cover Windows x64 user and machine scopes, Ubuntu x64 and both Mac architectures for supported editions.
- [ ] Run the P3 measurements, P4 contracts, P5 browser and offline matrix, P6 applications, P7 locked builds, P8 debugging and P9 recovery. Record host-specific failures and exact repair or deferral decisions.
- [ ] Exercise real keyboards, assistive technology, low-memory and removable-media use. Keep [participant evidence](../editor-study.md) pending. No scripted result counts as a learner observation. Obtain an explicit disposition of unmet requirements before promotion.
- [ ] Publish an internal pass, fail, deferred or blocked matrix with owners, reproducible evidence, compatibility changes and residual risks. Any changed bytes trigger a new candidate identity and the affected replays. Withhold promotion on blocking defects or missing mandatory review.
