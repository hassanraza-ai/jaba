# I10 · Download and first run

[Programme](README.md) · [Coordination](../to-1.0.md)

Add a bilingual entry point to the guide. Keep script-free navigation and a visible manual OS and CPU selector. Suggestions are local hints. Never download or execute automatically.

## Acceptance

- [x] Match the release manifest to Windows x64, Ubuntu x86-64 and both Macs. Show release, channel, package type, sizes, integrity and signing status, prerequisites and alternatives including browser practice.
- [x] Connect install, editor choice, one working greeting, typo repair, troubleshooting, offline instructions, older versions and rollback. Use real shipped commands and links only.
- [x] Verify checksums, broken links, narrow screens, keyboard access, script-disabled use and incorrect architecture selection on a staged site. Retain old downloads and respect the separate deployment decision.

## I10.1 · Staged guide

- [x] `python scripts/pages.py --guide-only` creates `dist/pages/install.html` with direct links to all six v0.12.0-beta.1 packages. Every hosted guide page links to Install. The beta route points there too. Visitors can choose Windows x64, Ubuntu 24.04 x86-64 or a Mac architecture, see prerequisites, compare a checksum, run a program and find the previous release. The browser hint never hides a platform or starts a download.
- [x] `python tests/download_page.py dist/beta-release` compared byte sizes and SHA-256 with the six original downloads and their published checksum list. Chromium checked 320, 360 and 1280 pixel layouts, keyboard selection, hidden and visible file counts, a disabled-script visit and local guide links. Strict MkDocs, ten offline pages, 240 references and 45 fragments passed. Keep the file catalog and the published checksums paired when updating the release.
- Staging is local. A separately authorized deployment must preserve downloads and the playground. Verify the new install page, actual downloads and any changed guide files online before marking deployment complete.

- [x] [Hosted guide checks](https://github.com/hassanraza-ai/jaba/actions/runs/53089732309) passed on d280571. The subsequent development quickstart passed a fresh strict build, 241 references, 45 fragments, browser search and the chooser test with actual release bytes.

The chooser is a guide. A visitor can switch from Intel to Apple Silicon or back to all platforms even when the browser guessed a different OS. It never infers CPU from browser identity or starts an installer. Automated checks cover correcting the selection, not running a wrong-CPU installer on a physical device.

- [x] Updated the guide for the standalone manager, private profiles and local workbook. Ran a strict MkDocs build, verified ten offline pages with 241 references and 45 fragments, checked all 15 executable lessons and tested search, RTL text, copying, keyboard use and two view widths in Chromium. The staged download page passed the six-package comparison again. No public content changed. [Hosted offline documentation on 6503756](https://github.com/hassanraza-ai/jaba/actions/runs/53111022164) also passed.

### Beta 2 on Pages

- [x] The [live chooser](https://hassanraza-ai.github.io/jaba/install.html) now selects from six beta 2 files. Confirmed platform selection, narrow screens, no-script navigation, checksums and rollback links. See the [publication record](../public-beta.md#second-public-beta) for the deployment, earlier downloads and verification.
