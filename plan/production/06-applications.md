# P6 · Applications written in Jaba

[Roadmap](README.md) · [Earlier applications](../quality/applications.md) · [School project](../school-application.md)

- [x] **Deferred to the community for later** by the owner. P7 can proceed with existing application fixtures. The application work and its acceptance checks below remain future community work.

## Community backlog

Build the application logic in Jaba using P1, P2 and P4. Reuse existing projects. Document external drivers and native bridges, and record the smallest language or library gap behind each workaround.

| Deliverable | First successful journey | Required recovery |
| --- | --- | --- |
| School system | Enrol a pupil, distinguish absence from zero and produce a report | Reject malformed import and restore a prior term |
| Inventory and accounting | Buy and sell stock, reconcile exact decimal totals | Reject overselling and recover a partial transaction |
| REST service | Create and read a record through a local client | Reject malformed data, handle cancellation and restart cleanly |
| Desktop application | Edit and save a mixed-script form with the keyboard | Preserve unsaved work on cancel or failed save |
| Data analysis | Aggregate a UTF-8 dataset and verify a reference report | Identify malformed rows and bound resource use |
| Package tooling | Inspect and verify a local dependency catalog from Jaba | Reject a changed package and retain the last usable cache |

- [ ] Give each application a maintained owner or mark it unmaintained. Supply fictional fixtures, commands, supported platforms, output, a failure transcript and an automated end-to-end test.
- [ ] Build from a new directory with a released kit. Repeat offline where supported. Verify saved data after restart, migration, backup and rollback. Track peak memory and timing in P3.
- [ ] Rehearse all six against the candidate. Feed reproducible gaps into P1, P4, P7 or P8 and rerun the original user journey after repairs.
