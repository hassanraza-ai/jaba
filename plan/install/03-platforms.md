# I3 · Platform installers

[Programme](README.md) · [Coordination](../to-1.0.md)

Retain separate portable formats. A standard install exposes jaba without asking the user to edit a profile. Do not write secrets or project files during setup.

## Acceptance

- [ ] Ubuntu 24.04 amd64 · install using apt, keep the payload under /opt and expose a package-owned command in /usr/bin. Check package conflicts, link target, predictable ownership, dependencies and purge.
- [ ] Windows x64 · support per-user and administrator-selected machine scope. Preserve existing environment entries and registry types. Test repair, changed PATH, fresh terminal, uninstall and cancellation under non-ASCII paths.
- [ ] macOS arm64 and x86_64 · use package receipts and system path discovery, test a login shell on each architecture and document exact receipt-based removal. Verify existing tools are preserved.
- [ ] Prepare channel-specific package definitions for apt, WinGet and Homebrew only when artifacts and update policies exist. Track signing, notarization and public repository approval separately.
