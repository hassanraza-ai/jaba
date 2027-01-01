# I1 · One installation layout

[Programme](README.md) · [Coordination](../to-1.0.md)

Start from scripts/kit.py. Keep the immutable bin, lib, share/jaba, guide, notices and examples payload together. Treat jaba-kit.json as inventory, never as permission to execute code. Use the real executable's directory for runtime lookup.

## Acceptance

- [x] Define discovery for system, private and portable scopes. Prefer an explicit trusted user selection, then the invoking installation. Report shadowed or incompatible tools with their versions. Never follow executable hints from the project.
- [x] Verify system entry points resolve to the expected kit from an unrelated folder, paths with spaces and Pashto letters, and a shell without developer setup. Exercise native compilation, LSP and removal.
- [x] Specify machine-readable health output, compatibility policy and scope ownership. Cover stale links, collisions and missing or mismatched runtime without modifying unrelated installations.

## I1.1 · Discovery contract in development

- [x] Define the schema and test PATH selection on Ubuntu. `jaba halat --json` reports schema 1, compiler distribution, optional source revision, runtime availability, required driver and its presence. `path` compares the invoking executable with the first Jaba found in absolute PATH entries. Values are `current`, `different` and `missing`. A portable copy may work without being on PATH. A warning leaves its own build status independent.
- `ok` applies to requested checks on the invoking installation. `native_build` is null if no probe ran. Paths appear only with `--show-paths`. An installed manifest triggers host, version, compiler and runtime digest checks. A loose development binary has no revision. Never interpret local inventory checks as publisher authentication.
- Windows and macOS checks are tracked in I3. Additional scope selection and editor fallback belong to I4 and I5.

- [x] [System registration evidence](11-acceptance.md) includes Ubuntu apt and removal, Windows per-user and all-users setup and macOS login shells. [Portable and classroom](09-offline.md) covers two mount points, Pashto directories and a path independent of the working directory. The hosted SDKs were preinstalled. A missing native tool still requires separate repair.

### Scope and compatibility

Use the native package manager or the original installer for the system entry. A private installation is selected only for `kit_manager.py run`. A portable installation is selected by invoking its own executable. A user-level editor override takes precedence in that editor. The [adapter policy](../../editors/vscode/README.md#find-the-compiler-after-installation) stops on ambiguous fallback. Diagnose a mismatch with `jaba halat --show-paths`. Check the other installation explicitly before changing anything. Never run an unknown PATH candidate to determine its version. The compiler and static runtime travel together. Replacing only one is a repair failure, even if both report the same version.

### Second pass

- [x] Ubuntu tests now inspect stale and duplicate PATH entries, a shadowing compiler, version metadata, unprintable version text and explicit path disclosure. The additive schema 1 `candidates` array reports current, stale, other-kit and unknown. A version from another manifest is an untrusted declaration. Unknown executables are never invoked. Only the explicitly invoked compiler's own paired runtime is used. The private manager checks the chosen digest before dispatch.
