# Jaba v0.12.0-beta.1 · Public preview

The owner authorized public beta packages, the playground and a GitHub prerelease. Keep v0.6.0 as the stable download. This beta follows the v0.11 development milestone. It makes no stable 1.0, licensing, signing, marketplace or support decision.

- [ ] In progress. Build the development compiler and matching runtime with explicit beta identification. Exercise each proposed package on the target host, check notices and record identities.
- [ ] Rebuild and test the full WebAssembly playground, catalog, offline files and workbook. Preserve the existing downloads.
- [ ] Publish verified artifacts and checksums from the owner account. Verify the release, deployment and rollback paths.
- [ ] Independent safety review and human acceptance remain open. Participant testing stays pending.

## Candidate checks

- The opt-in `jaba/public-beta` build reports 0.12.0-beta.1 in the CLI and language server. The project compatibility number stays 0.6.0. Package scripts verify the host, compiler, runtime, protocol and file digests. The Ubuntu beta uses a separate package name.
- The initial local Ubuntu 24.04 kit passed binary, language server, compile/link, corruption rejection and notice checks for 173 indexed dependencies. The ten-page offline guide passed the Chromium checks.
- Local WebAssembly passed 100 language cases, eight ownership rejection pairs, 240 arithmetic pairs and nine faults. Chromium passed 15 practice lessons, privacy, project ZIP, interrupted offline recovery and the 13-lesson workbook. The worker indexes 38 files including 26 ZIPs. These local checks precede the platform installer and publication checks.
