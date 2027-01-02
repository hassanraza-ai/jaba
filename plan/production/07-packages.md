# P7 · Package ecosystem

[Roadmap](README.md) · [Resolver and mirror](../packages.md) · [Distribution review](../owner-review.md)

**Developed internally for v0.15.** The [verification record](p7-results.md) covers private publication through offline recovery at 2543813. Public registration requires a separate owner decision. The owner deferred P6 applications to the community. P9 covers compiler updates separately.

- [x] Version metadata for compatibility, dependencies, source, authorship, license, artifact digest, supported targets and withdrawal. Define namespace ownership and dispute handling before public registration.
- [x] Exercise local paths and a private registry with compatible versions, conflicting requirements, cycles, unavailable releases and withdrawn packages. Deterministic inputs must produce a byte-identical lockfile.
- [x] Verify package content before extraction and activation. Reject traversal, unintended links, modified archives and excessive size. Keep inspection free of implicit project commands.
- [x] Seed an isolated cache, disconnect and rebuild two applications with locked dependencies. Simulate interrupted downloads and concurrent readers. Verify a failed update preserves both lockfile and working build.
- [x] Rehearse publish, search, install, update preview, withdrawal, audit log and restore with disposable identities. Provide Pashto diagnostics and an operator guide. Hold any public registry until identity, policy, hosting and access have owner approval.

## Archive checkpoint at 1ed939b

The Ubuntu 24.04 release build passed all 66 [existing checks](../../tests/packages.py) and rejected [18 malformed archives](../../tests/package_archives.py) even with matching digests. The transport checks compressed data, headers, file limits and paths before writing staged source files. The initial client returned add-command usage for `taza_ka --dry-run`.

## Private registry at 2543813

The [Ubuntu rehearsal](../../tests/package_ecosystem.py) passed with six identical locks, two fresh offline builds, rejected interruptions and successful recovery. [Operator instructions](../../docs/development.md#rehearse-a-private-registry-on-main) passed from a clean temporary directory. [Namespace and dispute policy](../packages.md#ownership-and-disputes) keeps public registration closed. Formatting, strict release Clippy, 73 Rust tests, 66 existing package checks, 18 malformed archives and guide checks passed. See the [Ubuntu Lite kit](p7-results.md#ubuntu-lite-kit) for the verified identities and second test run.
