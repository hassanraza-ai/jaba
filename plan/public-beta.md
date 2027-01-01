# Jaba v0.12.0-beta.1 · Public preview

The owner authorized public beta packages, the playground and a GitHub prerelease. Keep v0.6.0 as the stable download. This beta follows the v0.11 development milestone. It makes no stable 1.0, licensing, signing, marketplace or support decision.

- [x] Build the development compiler and matching runtime with explicit beta identification. Exercise each proposed package on the target host, check notices and record identities.
- [x] Rebuild and test the full WebAssembly playground, catalog, offline files and workbook. Preserve the existing downloads.
- [x] Publish verified artifacts and checksums from the owner account. Verify the release, deployment and rollback paths.
- [ ] Independent safety review and human acceptance remain open. Participant testing stays pending.

## Candidate checks

- The opt-in `jaba/public-beta` build reports 0.12.0-beta.1 in the CLI and language server. The project compatibility number stays 0.6.0. Package scripts verify the host, compiler, runtime, protocol and file digests. The Ubuntu beta uses a separate package name.
- The initial local Ubuntu 24.04 kit passed binary, language server, compile/link, corruption rejection and notice checks for 173 indexed dependencies. The ten-page offline guide passed the Chromium checks.
- Local WebAssembly passed 100 language cases, eight ownership rejection pairs, 240 arithmetic pairs and nine faults. Chromium passed 15 practice lessons, privacy, project ZIP, interrupted offline recovery and the 13-lesson workbook. The worker indexes 38 files including 26 ZIPs. These local checks precede the platform installer and publication checks.

## Public prerelease · 2027-01-01

[Release and downloads](https://github.com/hassanraza-ai/jaba/releases/tag/v0.12.0-beta.1) · [Setup and rollback](https://hassanraza-ai.github.io/jaba/beta.html) · [Practice](https://hassanraza-ai.github.io/jaba/playground/) · [Workbook](https://hassanraza-ai.github.io/jaba/playground/course/)

- The tag identifies [source e6659f6](https://github.com/hassanraza-ai/jaba/commit/e6659f60b4c1830b5cbaee80a99e15be5bcfcb06). All eight [workflows on the release revision](https://github.com/hassanraza-ai/jaba/actions?query=sha%3Ae6659f60b4c1830b5cbaee80a99e15be5bcfcb06) passed. The owner account authored the source and Pages commits and published the prerelease.
- The [native matrix](https://github.com/hassanraza-ai/jaba/actions/runs/53083389665) tested Ubuntu 24.04 x86-64 archive and Debian package, Windows x64 ZIP and per-user setup, and macOS packages on Intel and Apple Silicon. Each job exercised the kit on its host before exporting the files. Checked the four GitHub artifact digests, all six package digests and the portable manifests for Linux and Windows against this revision.
- The release links to [checksums](https://hassanraza-ai.github.io/jaba/downloads/v0.12.0-beta.1/SHA256SUMS) and packages on GitHub Pages. The separate release upload endpoint returned HTTP 401. No installer has a code signature or notarization.
- [Pages 92db1e5](https://github.com/hassanraza-ai/jaba/commit/92db1e5c63a03f912c58b2d46756c899932bbd1b) retained both older downloads and their digests. Compared the deployed guide, playground, workbook, catalog, six downloads and checksums with staged bytes. Chromium opened all ten guide pages at phone and desktop widths, ran the score example offline and opened the cached workbook and catalog.
- On Ubuntu, the exact portable beta printed `حسن — 18` and the exported register printed `100`. Use a UTF-8 aware ZIP tool for Pashto paths. The local legacy unzip utility changed `نمرې.txt`. Python’s zipfile preserved it. Switching the isolated PATH from v0.6.0 to the beta and back restored the original version and `سلام دنيا` output. Full application data recovery and the independent stable release review remain open.

### Published file digests

```text
e580c7ff7e9e99cf613088e661657edcf768118aa6fd33907073adc064540515  jaba-0.12.0-beta.1-linux-x86_64.deb
9880ca141f4375fc69446fd40f6fb024578ecc9c84b53de8901a81631b5c4897  jaba-0.12.0-beta.1-linux-x86_64.tar.gz
22198846a3aff510d645d5c4a84951a0f917b262bc82cc923cd1a85c94cf6e62  jaba-0.12.0-beta.1-macos-aarch64.pkg
35a52e8383dbeb3a53aeacdbcc5c81ebb510b6e77676bccf1175209afa928b31  jaba-0.12.0-beta.1-macos-x86_64.pkg
8f40eeacfbb44fbae15eb3367d44a068188b9c7e482178e48ec8a00e98d1abf7  jaba-0.12.0-beta.1-windows-x86_64-setup.exe
219546976b21bd84d75f8499a1298502012f2774e6b64a0a5c6ad130a7eedba7  jaba-0.12.0-beta.1-windows-x86_64.zip
```

## Second public beta

**In progress.** The owner requested a second GitHub prerelease and an updated Pages site. Keep v0.6.0 stable, preserve v0.12.0-beta.1 and leave participant testing pending. The owner selected Apache-2.0 only for original Jaba material. Preserve all applicable third-party terms. This approval covers the second GitHub beta and Pages. Marketplace submission, external package registries, code signing, notarization and stable promotion are separate.

- [x] Prepare v0.12.0-beta.2 with distinct native package versions, prior-kit compatibility and an upgrade and rollback guide.
- [x] The owner selected [Apache License 2.0](../LICENSE) on 2027-01-01. See [scope and runtime redistribution](../LICENSING.md). The license applies to this revision onwards.
- [ ] Verify the license and dependency notices in the packaged files.
- [ ] Validate the native packages, offline guide, playground and download chooser. Record the exact source, checksums and known limitations.
- [ ] Publish the prerelease and Pages from the owner account. Verify the live downloads, prior versions, documentation and practice environment.

### Candidate preparation

- Local test builds report 0.12.0-beta.2 in both the CLI and language server. Locked workspace formatting, strict Clippy and all 69 Rust tests passed. A synthetic store upgraded from beta 1 and rolled back. A real portable Ubuntu run verified switching, native compilation, repair, selection and removal with the first beta.
- The first isolated dpkg run lacked /usr/sbin in its test PATH. The next guide check caught external links in offline pages. Restored the host utilities and used kit-local references. Checked 173 native dependency notice entries and the Rust library notice inventory. These local runs are preparation only. Use the hosted artifact hashes for publication.
