# P7 · Package ecosystem

[Roadmap](README.md) · [Resolver and mirror](../packages.md) · [Distribution review](../owner-review.md)

**In progress for v0.15.** Use P2 kit identities, P4 package contracts and existing projects. The owner deferred P6 to the community. Keep application libraries separate from P9 compiler updates.

- [ ] Version metadata for compatibility, dependencies, source, authorship, license, artifact digest, supported targets and withdrawal. Define namespace ownership and dispute handling before public registration.
- [ ] Exercise local paths and a private registry with compatible versions, conflicting requirements, cycles, unavailable releases and withdrawn packages. Deterministic inputs must produce a byte-identical lockfile.
- [ ] Verify package content before extraction and activation. Reject traversal, unintended links, modified archives and excessive size. Keep inspection free of implicit project commands.
- [ ] Seed an isolated cache, disconnect and rebuild two applications with locked dependencies. Simulate interrupted downloads and concurrent readers. Verify a failed update preserves both lockfile and working build.
- [ ] Rehearse publish, search, install, update preview, withdrawal, audit log and restore with disposable identities. Provide Pashto diagnostics and an operator guide. Hold any public registry until identity, policy, hosting and access have owner approval.

## Checkpoint on c778334

The Ubuntu 24.04 release build passed all 66 [existing checks](../../tests/packages.py) and rejected [18 malformed archives](../../tests/package_archives.py) even with matching digests. The transport checks compressed data, headers, file limits and paths before writing staged source files. The initial client returned add-command usage for `taza_ka --dry-run`. Next verify inspection, private registry operations and recovery with two clients.
