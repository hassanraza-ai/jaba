# I1 · One installation layout

[Programme](README.md) · [Coordination](../to-1.0.md)

Start from scripts/kit.py. Keep the immutable bin, lib, share/jaba, guide, notices and examples payload together. Treat jaba-kit.json as inventory, never as permission to execute code. Use the real executable's directory for runtime lookup.

## Acceptance

- [ ] Define discovery for system, private and portable scopes. Prefer an explicit trusted user selection, then the invoking installation. Report shadowed or incompatible tools with their versions. Never follow executable hints from the project.
- [ ] Verify system entry points resolve to the expected kit from an unrelated folder, paths with spaces and Pashto letters, and a shell without developer setup. Exercise native compilation, LSP and removal.
- [ ] Specify machine-readable health output, compatibility policy and scope ownership. Cover stale links, collisions and missing or mismatched runtime without modifying unrelated installations.
