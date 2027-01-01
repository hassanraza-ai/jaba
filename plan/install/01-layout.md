# I1 · One installation layout

[Programme](README.md) · [Coordination](../to-1.0.md)

Start from scripts/kit.py. Keep the immutable bin, lib, share/jaba, guide, notices and examples payload together. Treat jaba-kit.json as inventory, never as permission to execute code. Use the real executable's directory for runtime lookup.

## Acceptance

- [ ] Define discovery for system, private and portable scopes. Prefer an explicit trusted user selection, then the invoking installation. Report shadowed or incompatible tools with their versions. Never follow executable hints from the project.
- [ ] Verify system entry points resolve to the expected kit from an unrelated folder, paths with spaces and Pashto letters, and a shell without developer setup. Exercise native compilation, LSP and removal.
- [ ] Specify machine-readable health output, compatibility policy and scope ownership. Cover stale links, collisions and missing or mismatched runtime without modifying unrelated installations.

## I1.1 · Discovery contract in development

- [x] Define the schema and test PATH selection on Ubuntu. `jaba halat --json` reports schema 1, compiler distribution, optional source revision, runtime availability, required driver and its presence. `path` compares the invoking executable with the first Jaba found in absolute PATH entries. Values are `current`, `different` and `missing`. A portable copy may work without being on PATH. A warning leaves its own build status independent.
- `ok` applies to requested checks on the invoking installation. `native_build` is null if no probe ran. Paths appear only with `--show-paths`. An installed manifest triggers host, version, compiler and runtime digest checks. A loose development binary has no revision. Never interpret local inventory checks as publisher authentication.
- Windows and macOS checks are tracked in I3. Additional scope selection and editor fallback belong to I4 and I5.
