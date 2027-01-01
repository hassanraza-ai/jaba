# I5 · Connect existing editors

[Programme](README.md) · [Coordination](../to-1.0.md)

Follow editors/README.md and the E1 protocol. Use jaba khidmatgar over stdio. Match capability and compiler identity. A missing editor is optional. Never scan project content or launch a discovered editor during detection.

## Acceptance

- [x] Discover installed clients from trusted OS locations and explicit paths. Explain missing fonts, unavailable protocol features and version conflicts. Test a GUI launched without the terminal environment.
- [x] Offer separate connect and disconnect actions for detected clients. Preview exact edits, preserve user choices, back up settings and avoid duplicates. No silent installs or automatic workspace commands.
- [x] Verify J1001 after an emoji, walika completion, a repair, format, navigation, run and debug where supported. Record the exact client version and compiler path for local testing. Redact shared diagnostics.

## I5.1 · Editor finds installed Jaba

- [x] Private VS Code and VSCodium adapter 0.6.4 now has a fallback when a GUI does not inherit PATH. See [lookup order](../../editors/vscode/README.md#find-the-compiler-after-installation). `node tests/editor-paths.js` passed simulated missing PATH, wrong host, explicit override, path precedence, an ambiguous pair and Unicode folders. `node tests/editor-trust.js` confirmed a restricted workspace stays inactive.
- Local VSIX packaging passed. See I6 for Linux editor hosts and I5.2 for discovery from Jaba. This adapter is not published.

## I5.2 · Jaba finds clients

- [x] `jaba editor` and `jaba اېډيټر --json` detect available command-line launchers for ten clients. Absolute PATH entries only. No editor runs. A missing launcher does not prove the graphical application is absent.
- [x] [Preview and connect](../../editors/README.md#connect-from-a-development-build) Neovim, Helix and Vim. `tests/editor_setup.py` passed against an Ubuntu release build with a disposable profile. Existing files, changed settings, dangling links, partial collisions and repeat setup were checked. Removal requires a receipt and exact matching contents. The first implementation refuses a merge, so personal files need no backup.
- See the second pass below for five profiles and two merge previews. Check additional clients and editions separately.

## I5.3 · Graphical clients

- [x] The CLI now reports a separate `desktop_entry` in schema 1. It checks conventional Programs locations on Windows, application metadata on macOS and Linux desktop files including Flatpak and Snap. It never executes or interprets a launcher. The manager lists such hints separately. A stale entry alone is insufficient evidence of a working editor.
- Ubuntu passed a simulated menu entry with a non-running command, PATH isolation and path redaction. Formatting, strict Clippy, 69 workspace tests and the Tk session passed locally. Native runners now include the editor setup fixture.

- [x] [Desktop checks at f1941b9](https://github.com/hassanraza-ai/jaba/actions/runs/53106443131) passed the same isolated editor presence, repeat setup, personal edits, collision and removal fixture on Windows x64, Apple Silicon and Intel Mac hosts. The menu entries are fixtures. The real Linux editor tests are listed in [I6](06-clients.md).

- [x] Ubuntu tested explicit absolute launcher inspection with no execution or path disclosure, rejected relative and missing launchers, and checked five reversible client profiles. See [profile and font guidance](../../editors/README.md#installed-editor-profiles). Physical font and keyboard accessibility remain open.

- [x] [Existing user profiles](../../editors/README.md#existing-settings-in-helix-and-sublime-text) support separate preview, apply and disconnect. The optional Python helper accepts explicitly named files. `python tests/editor_profile.py` checked existing unrelated settings, CRLF preservation, missing final newline, malformed and duplicate input, personal changes after setup, repeated connection and exact restoration. Preview is local because it can contain private settings. Standalone files remain under the native receipt checks.

### Installed tools and clients

- [x] For an installed test kit set `JABA_TEST_BIN` to its absolute bin folder and run `sh tests/clients.sh` with Helix and Neovim available. The local Helix 25.07.1 (a05c151b) and Neovim 0.11.5 replay on Linux used `$REPO/dist/i9-2391d39/kit/bin/jaba` at 2391d39. The script verifies the resolved executable locally. Keep the profile and checkout names out of shared diagnostic reports.
- [x] In Neovim, the J1001 location followed the emoji at the correct byte column. Roman completion offered `وليکه` with detail `walika`. The client applied the server's edit, waited for diagnostics to clear and navigated to the original definition. Formatting, copy, undo and mixed Unicode text survived. Helix checked diagnostics and formatting, with no extra text-object, indentation or highlighting queries. Run and debug use the [separate VS Code and VSCodium host tests](06-clients.md). The [updated editor workflow](https://github.com/hassanraza-ai/jaba/actions/runs/53108890563) passed on df318d1.

- [x] `tests/manager_package.py` launched the standalone GUI on Linux with a temporary home, a separate working directory and only /usr/bin and /bin in PATH. The manager uses the paired executable even when that path has no Jaba. [VS Code and VSCodium](https://github.com/hassanraza-ai/jaba/actions/runs/53109810598) passed the extension tests. Explicit launcher inspection, font hints and conflicts are described in the client guide.
