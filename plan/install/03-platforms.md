# I3 · Platform installers

[Programme](README.md) · [Coordination](../to-1.0.md)

Retain separate portable formats. A standard install exposes jaba without asking the user to edit a profile. Do not write secrets or project files during setup.

## Acceptance

- [x] Ubuntu 24.04 amd64 · install using apt, keep the payload under /opt and expose a package-owned command in /usr/bin. Check package conflicts, link target, predictable ownership, dependencies and purge.
- [x] Windows x64 · support per-user and administrator-selected machine scope. Preserve existing environment entries and registry types. Test repair, changed PATH, fresh terminal, uninstall and cancellation under non-ASCII paths.
- [x] macOS arm64 and x86_64 · use package receipts and system path discovery, test a login shell on each architecture and document exact receipt-based removal. Verify existing tools are preserved.
- [x] Prepare channel-specific package definitions for apt, WinGet and Homebrew only when artifacts and update policies exist. Track signing, notarization and public repository approval separately.

## Native registration

- Reproduced the absent Ubuntu command. The new Debian payload adds a relative package-owned link under `/usr/bin`. Only one development or beta Debian package can own that entry. Use the portable kit for a parallel installation. Python is optional for diagnostics.
- Ran `python3 tests/ubuntu_package.py /tmp/beta-test/final` against a clean Ubuntu 24.04 private dpkg root with the beta compiler. The archive, registered command, template, greeting, editor probe, school project, 54-line register replay and purge passed. The unprivileged root could not append to the host dpkg log. It left the host installation untouched.
- Windows setup offers per-user and administrator modes. The path registration records its own addition for uninstall. macOS registers the kit through `/etc/paths.d`. Open a new login shell after setup. See the subsequent hosted tests below. No published installer has changed.

- [x] [Hosted registration checks at c8bed8b](https://github.com/hassanraza-ai/jaba/actions/runs/53087948705) passed Intel and Apple Silicon zsh login-shell discovery and Windows x64 per-user PATH registration and restoration. The tests created a project, checked and ran it, then removed the installation. The Windows build tools were preloaded for this first run. [Later system checks](11-acceptance.md#system-installation-checks) cover the administrator installation, sanitized Windows process and real Ubuntu apt transaction.

- [x] [Integrated package matrix](11-acceptance.md#integrated-development-build-f1941b9) records tested installer and manifest hashes for each platform. macOS tests check a clean installation path, receipt lookup, login shell and scoped removal. The second pass below adds collision, repair and interactive cancellation checks. Packaging a new build remains separate from distributing one.

### Second pass in progress

The new Windows preflight rejects invalid paths and unrelated kit folders before file installation. The Windows test adds missing-file repair, duplicate detection and an unrelated PATH change before uninstall. A macOS preinstall hook refuses to replace an existing registration or kit. The hosted fixture tries an occupied registration first. Each prepared installation times creation, explicit compilation, native output and execution. Record results from the hosted matrix before accepting these cases.

### Distribution review files

- [x] `python scripts/channel_drafts.py dist/beta-release dist/channel-review` prepares only the existing v0.12.0-beta.1 artifacts. It verifies all six byte counts and digests before creating a flat Debian pool with Packages and Packages.gz, a WinGet per-user Inno installer and version manifest, and a Homebrew cask for Intel and Apple Silicon. The release contains links to the [Pages packages](https://hassanraza-ai.github.io/jaba/downloads/v0.12.0-beta.1/SHA256SUMS). There are no attached GitHub release assets.
- `python tests/channel_drafts.py dist/beta-release` checked the beta package name and version, compressed apt index, WinGet scope and URL, Mac architecture hashes and a rejected checksum list. A disposable Ubuntu Ruby interpreter checked cask syntax. The beta macOS receipt follows the e6659f6 packager. Native WinGet validation and Homebrew audit still require their hosts and complete approved metadata.
- Pin this prerelease to the beta channel only. Never automatically replace a stable installation. Keep old packages and require explicit approval to replace the version after a backup and tested uninstall. The apt Release signature, WinGet publisher and license manifest, registry identities, notarization and approval are intentionally absent. Do not submit the drafts or add an unsigned package source.

- [x] [Both Mac architectures](https://github.com/hassanraza-ai/jaba/actions/runs/53108890546) preserved the existing test registration and rejected installation into that conflict. After the fixture cleared its own entry, the new package installed, registered a login shell, produced a greeting and was removed by the receipt procedure. Verify the exact paths and save personal files before following [the removal steps](../../docs/development.md#windows-and-macos-development-packages).

- [x] [Windows x64 wizard check at 2033bf0](https://github.com/hassanraza-ai/jaba/actions/runs/53110756386/job/164463923985) canceled the real setup wizard on a disposable runner and verified its cancellation code, absent installation directory and unchanged PATH. Both installation scopes then passed build, GUI, registry, repair and removal checks. User-specific repair and a subsequent PATH edit were tested in the current-user scope. The machine-scope run used a clean registry-derived environment.

### Beta 2 channel review

- [x] Regenerated private apt, WinGet and Homebrew definitions against [the six published files](https://hassanraza-ai.github.io/jaba/downloads/v0.12.0-beta.2/SHA256SUMS) and the 210029e3da1d Mac receipt suffix. Checked the Debian version, apt index, installer URL and digest, architecture hashes and mismatched input rejection. These drafts do not publish a package feed or register a publisher.
