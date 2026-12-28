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

These are planned commands. The example uses `http` as a placeholder package name.

## Proposed checks

- Add the same package using each spelling in separate projects. Compare the resulting manifest and dependency resolution.
- Resolve a GitHub dependency to an exact revision. Check that a second build reuses it even if the upstream branch moves.
- Repeat a build offline with a complete cache. Remove a cached dependency in a test copy and check that the diagnostic identifies what is missing.
- When two requirements conflict, show both dependency paths and their version requirements in Pashto.

## Open decisions

Choose the manifest fields, lockfile name and format, policy for local paths, registry authentication and package publication checks.
