# I3 · Platform installers

[Programme](README.md) · [Coordination](../to-1.0.md)

Retain separate portable formats. A standard install exposes jaba without asking the user to edit a profile. Do not write secrets or project files during setup.

## Acceptance

- [x] Ubuntu 24.04 amd64 · install using apt, keep the payload under /opt and expose a package-owned command in /usr/bin. Check package conflicts, link target, predictable ownership, dependencies and purge.
- [ ] Windows x64 · support per-user and administrator-selected machine scope. Preserve existing environment entries and registry types. Test repair, changed PATH, fresh terminal, uninstall and cancellation under non-ASCII paths.
- [ ] macOS arm64 and x86_64 · use package receipts and system path discovery, test a login shell on each architecture and document exact receipt-based removal. Verify existing tools are preserved.
- [ ] Prepare channel-specific package definitions for apt, WinGet and Homebrew only when artifacts and update policies exist. Track signing, notarization and public repository approval separately.

## In progress · native registration

- Reproduced the absent Ubuntu command. The new Debian payload adds a relative package-owned link under `/usr/bin`. Only one development or beta Debian package can own that entry. Use the portable kit for a parallel installation. Python is optional for diagnostics.
- Ran `python3 tests/ubuntu_package.py /tmp/beta-test/final` against a clean Ubuntu 24.04 private dpkg root with the beta compiler. The archive, registered command, template, greeting, editor probe, school project, 54-line register replay and purge passed. The unprivileged root could not append to the host dpkg log. It left the host installation untouched.
- Windows setup offers per-user and administrator modes. The path registration records its own addition for uninstall. macOS registers the kit through `/etc/paths.d`. Open a new login shell after setup. See the subsequent hosted tests below. No published installer has changed.

- [x] [Hosted registration checks at c8bed8b](https://github.com/hassanraza-ai/jaba/actions/runs/53087948705) passed Intel and Apple Silicon zsh login-shell discovery and Windows x64 per-user PATH registration and restoration. The tests created a project, checked and ran it, then removed the installation. The Windows build tools were preloaded for this first run. [Later system checks](11-acceptance.md#system-installation-checks) cover the administrator installation, sanitized Windows process and real Ubuntu apt transaction.

- [x] [Integrated package matrix](11-acceptance.md#integrated-development-build-f1941b9) records tested installer and manifest hashes for each platform. macOS tests check a clean installation path, receipt lookup, login shell and scoped removal. Existing-tool coexistence and Windows interactive repair and cancellation need additional fixtures. Packaging a new build remains separate from distributing one.

### Second pass in progress

The new Windows preflight rejects invalid paths and unrelated kit folders before file installation. The Windows test adds missing-file repair, duplicate detection and an unrelated PATH change before uninstall. A macOS preinstall hook refuses to replace an existing registration or kit. The hosted fixture tries an occupied registration first. Each prepared installation times creation, explicit compilation, native output and execution. Record results from the hosted matrix before accepting these cases.
