# Package management

[Plan](../PLAN.md) · [Modules](modules.md) · [Toolchain](toolchain.md)

## Agreed architecture

Jaba includes a package manager in the unified `jaba` tool. Projects store configuration and dependency requirements in `jaba.toml`. Dependencies can come from a central Jaba registry, GitHub or a local path.

Use semantic versioning and resolve dependencies automatically. A lockfile records the selected versions and sources so another build can reuse the same resolution. Support offline builds when the required dependencies are available locally.

## Approved commands

| Operation | Pashto | Roman Pashto alias |
| --- | --- | --- |
| Add | `jaba شامل_کړه http` | `jaba shamil_ka http` |
| Remove | `jaba لرې_کړه http` | `jaba lare_ka http` |
| Update | `jaba تازه_کړه` | `jaba taza_ka` |
| Publish | `jaba خپور_کړه` | `jaba khpor_ka` |

These commands are implemented in the development build. The example uses `http` as a placeholder package name.

## Required checks for the package milestone

- Add the same package using each spelling in separate projects. Compare the resulting manifest and dependency resolution.
- Resolve a GitHub dependency to an exact revision. Check that a second build reuses it even if the upstream branch moves.
- Repeat a build offline with a complete cache. Remove a cached dependency in a test copy and check that the diagnostic identifies what is missing.
- When two requirements conflict, show both dependency paths and their version requirements in Pashto.

## Project milestone policy

Use `jaba.toml` with package name, version, minimum compiler version, entry path and dependencies. Write the exact resolved graph, source URLs, versions, full Git revisions and registry artifact checksums to `jaba.lock`. A locked build rejects manifest drift. Resolve relative paths within the workspace and reject publishing unresolved local dependencies. Require explicit registry authentication for publication, keep credentials outside project files and preview the file list before upload. The preview compiler performs no dependency downloads.

## Development build

A root manifest may use `math = {path="vendor/math", version="^1"}`, `math = {github="owner/repository", rev="main", version="^1"}` or `math = "^1"` under `[dependencies]`. A library supplies a matching package name and an exported module at its entry. Import its name like any other module. Only direct dependencies are visible to a package.

[Resolution](../crates/project/src/packages.rs) tries compatible releases in descending semantic version order. A repeated requirement must select the same source and version. Reuse a prior selection when compatible. Retry alternatives when constraints conflict. Report both paths on an unsatisfiable version conflict. Limit the graph to 128 dependency packages and 512 edges.

The lock records a SHA-256 of the exact manifest, source identity, selected version, full GitHub commit, archive and source digests, and dependency names. Check and build never fetch dependencies. Add and remove update the TOML and lock after resolution succeeds. Explicit refresh re-evaluates branches and registry versions. Changes in local dependency source also require refreshing. Use `--offline` for cached resolution. Use `--locked` to insist on a lock even with no dependencies.

The [transport](../crates/project/src/transport.py) uses isolated Python 3.11+ for explicit remote operations. Registry reads use a configured HTTPS base or an absolute local mirror directory. A legacy package directory exposes `index.json` mapping versions to SHA-256 digests and one `VERSION.tar.gz` per version. Archives have one root folder. Only the manifest and source files are installed. A configured registry can accept authenticated HTTPS POST to that archive path. Publication defaults to a preview. An upload requires `--publish` and `JABA_TOKEN`. No central server has been deployed.

The [test fixtures](../tests/packages.py) use local registry and GitHub mirrors. They check changes to a branch, cache integrity, incompatible and compatible constraints, archive boundaries and missing credentials. A live remote publication or deployment is outside these checks.

## Development mirror policy

Try the [package client](../examples/package-client) with an isolated cache. This policy covers private test mirrors. No public namespace is allocated.

- The mirror maintainer keeps one owner per canonical package name, reviews transfers and keeps a contact for maintenance. Check spelling and confusingly similar names before adding an entry. Record the compiler requirement and direct dependencies in the manifest. An exported module has the same name as its package.
- Treat released version bytes as immutable. Use a new version for changed sources. Check backward compatibility with a previous client before updating its constraint. Reserve a major version change for an incompatible stable interface. Keep a tested lock and matching cache for rollback.
- In a legacy mirror only, withdraw a version from new selection by removing its index key. Keep the original bytes and digest for audit and recovery. Explicit refresh may choose an older compatible version. A fully withdrawn dependency cannot be refreshed. A verified cached lock remains usable offline, so notify consumers separately if they must stop using a version.
- Preview the file list before sharing. The archive contains `jaba.toml` and Jaba sources under `src`. Preview warns when a declared foreign library is absent. Independently install the [database](../examples/databases), [frame](../examples/frames), [editor](../examples/editor) and [ledger](../examples/ledger) projects from their complete directories with the listed host prerequisites. The archive omits Python, GTK windows, helper scripts, fixtures, host binaries and external notices.

## Archive limits

Before any file is written, the transport checks the expected registry digest, decompresses at most 36 MiB including headers, and inspects at most 4,096 entries under one root. The compressed and total payload limits are each 32 MiB. Each file is at most 4 MiB, with a 256 KiB manifest. Only ordinary files and directories are accepted. Path aliases, duplicate or case-colliding names, links and special files fail. Only the manifest and Jaba sources reach the cache. A competing installation must match the staged bytes before reuse.

## Private registry schema 1

Follow the [operator rehearsal](../docs/development.md#rehearse-a-private-registry-on-main) with the [private registry commands](../crates/project/src/registry.py). Use an absolute directory with restricted write access, a separate cache and disposable labels. Neither a token nor a remote server is involved. `khpor_ka --private` is distinct from the existing authenticated HTTPS upload.

- Each canonical package name has its own directory, immutable `VERSION.tar.gz` files and an atomically replaced `index.json`. The JSON object has `schema` equal to 1, `name`, `owner`, `releases` keyed by SemVer and an ordered `audit`. Unknown schemas, duplicate keys, inconsistent histories and missing fields fail. The legacy version-to-digest map remains readable. Create a fresh registry to adopt schema 1.
- Each release records `compiler` as the minimum compiler version, `dependencies` from the manifest, `sha256` of the compressed artifact, `withdrawn` as null or a reason, and `info` from the sidecar. The latter contains authors, source, license text identifier and targets. Identity, compiler and dependency declarations are checked against archive contents. Operators must verify authors, source provenance, target claims and license rights separately.
- Each event records the UTC time, actor, action, version, digest and reason. A per-name writer guard serializes changes. The archive goes first, then a single index replacement commits visibility and history together. Restore requires matching original bytes. Back up this directory separately. This rehearsal does not offer tamper-proof logs or crash durability across power loss.
- Fresh resolution and explicit refresh exclude withdrawn releases and unsupported host or compiler versions. A digest change for an existing pin at the same source and version fails. The lock format is unchanged. A locked build checks its manifest and cached source tree offline. It cannot learn about withdrawals or re-evaluate remote target declarations. Re-resolve on a new target before relying on support there.
- Preview uses the same solver and may fill the cache. It never writes the project manifest or lock. Build, test, foreign providers and project scripts are never part of inspection. Test the result in a copy before accepting a new dependency.

### Ownership and disputes

Only a trusted operator may write the rehearsal directory. Reserve names after checking canonical spelling, case, visually similar Pashto and Latin identifiers, standard modules, prior use and the submitter's authority. First private publication records one owner label. Only that label may publish further versions, withdraw or restore. No automated transfers or public claims are available.

For a dispute, stop changes for that name, preserve the directory and independent audit copy, and accept private evidence of prior use and control from each party. An uninvolved maintainer reviews the evidence, records the reason and notifies both parties. Escalate unresolved cases and appeals to the project owner. Keep the freeze until written resolution. A transfer requires both parties' verified consent or the owner's documented decision, a separate reviewed migration and preservation of all prior digests and history. Never reassign a withdrawn name automatically.

Public registration remains closed pending explicit owner approval of verified identities, namespace and dispute policy, hosting, access controls and incident response. This work provides no public service, compiler update channel or signing authority.
