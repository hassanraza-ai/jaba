# Q6 · Release and recovery

[Public beta v0.12.0-beta.2](../public-beta.md) is available for testing. v0.6.0 remains the stable download. The 1.0 release decision stays open.

[Quality index](README.md) · [Current hold](../release-review.md) · [Owner checklist](../owner-review.md) · [Upgrade and rollback](../compatibility.md)

**Hold stable 1.0 publication.** v0.6.0 remains public. This cycle creates development evidence only.

- [x] Summarize Q1–Q5 with exact sources, passed and failed checks, performance limits, pending evidence and known incompatibilities. Include what can be recovered offline.
- [ ] On a frozen candidate, restore the previous matching compiler and runtime, original project, data backup and guide in isolation. Verify earlier output, locked dependencies and a fresh edit before recommending any rollout.
- [ ] Obtain independent engineering and package review. List rights for each target, dependency notices, support periods, signing identity, incident contact and backup maintainer. Apache-2.0 is approved for original Jaba material. Contribution terms and stable distribution still need separate decisions.
- [ ] Resolve or explicitly defer external acceptance with documented limits. Keep pending participant and device work visible. Publish only after explicit authorization for the named revision and channels.

If authorized later, stage the matching guide and playground alongside downloads. Test checksums, signatures, offline search, exported project and one clean installation before promoting. For a failed promotion stop distribution, keep prior assets reachable, record affected versions and follow the owner-approved rollback and reporting procedure.

## Development assessment at da1f3c1

* **Reproducible installation reports.** [Q1](identity.md) produced version, host, source and binary identities without executing the compiler. Preserve the compiler and runtime together. Compare the digest for that channel. A matching 0.6.0 version string is insufficient.
* **Correctness and cost.** [Q2](runtime.md) kept a measured allocation reduction. The first experiment had inconsistent times and was dropped. Its initial revert at 5b00d4b failed compilation. The missing binding was restored at 56e1bfb. The packaged audit on the integrated revision passed. A material performance gap remains and the runtime needs independent review.
* **Learning and application workflows.** [Q3](authoring.md) repaired unrelated examples and misleading suggestions. [Q4](applications.md) checked a shop against a separate calculation and the school register through native, browser and backup recovery. No real classroom data was used.
* **Recovery rehearsal.** [Q5](verification.md) exercised an interrupted update and restored school data with v0.6.0. A previous compiler, matching runtime, source, lock, original database and offline guide should remain available before any upgrade. Preserve both copies until the reports agree. The shop restarts at zero and needs the original input file to reconstruct stock.
* **External limits.** The earlier [host discrepancy](../candidate.md#comparing-the-runner-record) is still open. Obtain the matched environment and independent operator. The owner must select a candidate and support scope, resolve rights and authorize any distribution. Keep the participant study pending. There is no new evidence for real IME, screen reader or physical mobile acceptance.

**Development outcome.** [Q5](verification.md#automated-results-by-workflow) passed all eleven required jobs on da1f3c1. This closes the development rehearsal. It does not grant release authority. None of the earlier failures on the incomplete split revert are counted as passes. The restored implementation and its regression ran on the integrated revision.

The next independent reviewer can use the [shared board](../to-1.0.md) to claim S1.0.3, identify differences from the [earlier boundary review](../reliability-review.md) and record the inspected revision, selected packages, limits and findings. Reopen the affected module for any correctness failure before recommending a candidate.
