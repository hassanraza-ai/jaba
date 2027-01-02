# P10 · Language and compatibility contract

[Roadmap](README.md) · [Specification](../spec.md) · [Compatibility baseline](../compatibility.md)

**Planned for v1.0-rc.1.** Consolidate P1–P9 decisions. Pin the Pashto vocabulary and explicit Roman input rules, including exact Unicode forms and normalization.

- [ ] Map each normative clause to a numbered acceptance, rejection or boundary case. Cover syntax, inference, moves, borrowing, cleanup, numeric limits, fault propagation, concurrency, modules, ABI and standard library effects.
- [ ] Separate the distribution version from project compatibility, runtime ABI, editor protocol, package metadata and persisted data versions. Test supported and unsupported combinations with exact diagnostics and repair instructions.
- [ ] Replay old projects, locks, examples, lesson exports, saved data and editor fixtures from v0.6.0 and both betas. Preserve the original files. Compare pre- and post-migration behavior and verify reversal on copies.
- [ ] Classify each difference as defect, intentional change with migration, experimental exclusion or platform limitation. Define deprecation notice, support window and exception process before promising them.
- [ ] Freeze an indexed draft with executable examples and a change log. A changed rule reopens its cases, affected application tests and P1 review before candidate selection.

## P4 input compatibility

New composer hints are additive. Select `qamoos`, `tolga`, `kataar`, `karkai` or `utf8` to insert قاموس, ټولګه, کتار, کړکۍ or UTF8. For example, after selecting `rawra` and `qamoos`, the saved source is still `راوړه قاموس`. Existing source, including Latin identifiers, requires no edits. A closed output pipe now stops the catalog cleanly. Scripts can still use the exit status of a complete `jaba kitabtoon NAME` search to detect no matches.

P4 corrected a false success in directory creation. The beta accepted `فايل.پوښۍ("")` as a no-op. The development runtime now returns `غلطي` with `«» — د پوښۍ نوم وليکه`. To refer to the current directory use `فايل.پوښۍ(".")`. To create a child, supply a name such as `فايل.پوښۍ("نمرې")`. Handle the checked result in both cases. The parameter and result types are unchanged. [Regression and recovery](../../tests/systems.py).
