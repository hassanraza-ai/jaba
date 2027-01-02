# P8 · Which editor can I use?

[Checklist](08-editors.md) · [Setup and removal](../../editors/README.md) · [Debugger configuration](../../editors/vscode/README.md#graphical-debugging-on-main) · [Offline projects](p7-results.md)

For breakpoints inside an imported file, choose VS Code or VSCodium and the private 0.6.5 extension. For editing and checking from the terminal, use any UTF-8 editor. Run `jaba wagora` from the project folder. Run `jaba palatana` only after reviewing the code.

## Linux capability matrix

The table distinguishes a Jaba language definition from coloring, language-server features from shell commands, and project-aware editing from a complete project workflow. A dash means no integrated support verified in this configuration. Versions identify the tested builds. They are not minimum requirements.

| Client and tested version | Syntax | External tools or tasks | LSP | Graphical debugger | Full project workflow |
| --- | --- | --- | --- | --- | --- |
| VS Code 1.102.3 | Grammar and snippets | Check, build, run, test, docs, REPL | Completion, fixes, format, rename, navigation | Inline adapter | Yes, trusted folder |
| VSCodium 1.143.17232 | Same private VSIX | Same commands | Same tests | Inline adapter | Yes, trusted folder |
| Neovim 0.11.5 | File type and indentation | Terminal | Completion, repair, navigation, format | — | Manifest root, use CLI for tasks |
| Vim 9.1 | Vim syntax and file type | `:make` and quickfix | — | — | Saved file only |
| Helix 25.07.1 | File type, no Jaba highlight queries | Terminal | Diagnostics and format | — | Manifest root, use CLI for tasks |
| GNU Emacs 29.3 | Jaba mode and comments | Terminal | Eglot and Flymake | — | Explicit Eglot connection |
| Sublime Text 4215 | Syntax and selector | Terminal | Separate LSP package | — | File round trip and diagnostics |
| Zed 1.33.0 | File association | Terminal | Private 0.1.0 component | — | File round trip and diagnostics |
| IntelliJ IDEA, no IDE build verified | Plain text | External Tools recipe | — | — | Saved file only |
| PyCharm, no IDE build verified | Plain text | External Tools recipe | — | — | Saved file only |

The two JetBrains rows describe the supported fallback. With a saved copy of [score.jaba](../../examples/score.jaba) in a path containing spaces and Pashto, the absolute CLI and arguments `wagora "$FilePath$"` and `wachalawa "$FilePath$"` passed after expanding the file path and using its parent as the working directory. Output was `حسن — 18`. No JetBrains host was available. No native plugin, edition or LSP API is certified. [I6](../install/06-clients.md) retains that separate gate.

## How to repeat the checks

Use a clean profile and the compiler and runtime built together. Keep your own settings backed up. The [editor workflow](../../.github/workflows/editor.yml) builds the extension on a development machine. On a learner machine choose **Extensions → Install from VSIX** with a verified local copy. Uninstall through the same Extensions view. A compiler and its native tools are needed for native builds.

1. In a fresh terminal check `jaba --version` and `jaba halat --native`. Use `python3 scripts/editor_doctor.py --compiler /absolute/path/to/jaba --show-paths` to compare the selected executable and project root with **Jaba: Show compiler and project**. Keep local paths private. A version number alone cannot distinguish the development build from the older 0.6.0 release.
2. If paths disagree, set the absolute user-level `jaba.compilerPath`, then restart the language server. The extension ignores workspace overrides, rejects invalid explicit paths, uses absolute PATH entries in order and refuses ambiguous fallback installations. [Discovery](../../tests/editor-paths.js) simulates missing PATH, wrong host, conflicting kits and explicit selection. The [doctor](../../tests/editor-contract.py) rejects missing and incompatible binaries.
3. Open a trusted scratch file with `نوم="حسن"` on line one and `وليکه(نام)` on line two. J1001 should mark only `نام`. Apply the suggested `نوم`, follow its definition, rename both occurrences to `بل`, then undo twice. The [host test](../../tests/editor.js) compares UTF-8 offsets and formatting against the CLI, checks the executable used by tasks and verifies unchanged saved bytes. The [LSP suite](../../tests/lsp.py) separately negotiates UTF-8, UTF-16 and UTF-32 and checks a disconnected package graph.
4. In a restricted workspace edit as plain text. [The restricted fixture](../../tests/restricted.js) requires the compiler probe to stay untouched, the extension inactive and Run absent. Diagnostics are deliberately unavailable there. Opening a trusted file starts analysis. Running user code requires an explicit action.
5. Debug [school](../../examples/school/src/main.jaba), setting a breakpoint on line 8 of [حساب.jaba](../../examples/school/src/حساب.jaba). Inspect the value 16, step into and out of a call and continue. Expect 18 then 20. The [adapter test](../../tests/debug-adapter.js) checks nested frames and source paths. [Restart](../../tests/editor-restart.js) exercises a fresh child, retained breakpoints, cleared locals, a compiler error and Stop during restart. [Session isolation](../../tests/editor-stop.js) checks that terminating one debug session leaves the other running.

## Evidence and limits

- [Both extension hosts](https://github.com/hassanraza-ai/jaba/actions/runs/53306182502/job/165082842746) passed at 80afd5d with no external network routes. Both installed 0.6.0, updated to 0.6.5, reinstalled and removed the extension. [Client checks](https://github.com/hassanraza-ai/jaba/actions/runs/53306182502/job/165082843076) covered Vim, GNU Emacs and Zed. The older [Sublime Text host test](https://github.com/hassanraza-ai/jaba/actions/runs/52903072096/job/163782263609) is historical. P8 retested its settings and recovery.
- Local Ubuntu 24.04.5 x86-64 on AMD EPYC 9V74 used the [P7 binary and runtime digests](p7-results.md#reproduction), Clang 18.1.3, Python 3.12.3 and Node 24.22.3 for adapter tests. Compiler sources were unchanged. The local private VSIX SHA-256 was `90f75817ee5bc2f02a3fe8a5e26aceb79ae8b1c689ab6875fff6a13a68c136cf`. The bundle verifier checked 42 files and eight dependency notices. Separate builds have separate hashes.
- [Profile lifecycle](../../scripts/editor-lifecycle.sh) retained identical user settings in both local clients with npm, Node, Cargo and rustc absent from PATH. [Setup](../../tests/editor_setup.py) exercised five source adapters, repeat connection, collisions, changed files and removal. [Profile merging](../../tests/editor_profile.py) recovered the exact original Helix and Sublime files. [Live Helix and Neovim](../../tests/clients.sh) passed on the Linux host with the staged Lite CLI.
- Reproduce with `node tests/editor-restart.js "$cli"`, `node tests/debug-adapter.js "$cli" --project`, `node tests/editor-stop.js "$cli"`, `python3 tests/lsp.py "$cli"` and `python3 tests/editor-cancellation.py "$cli"`. The cancellation fixture verified a subsequent edit after a cancelled request. Inputs are fixed fixtures.

### Keyboard and accessibility

Automated keyboard events in the two extension hosts exercised Ctrl+Space, Escape, Tab and Ctrl+Z. One undo restored the Roman word. Ordinary Tab inserted four spaces. Dictionary insertion, mixed selections, emoji, combining marks and both digit families survived editing and reopening. The host used high contrast, 26 px text and accessibility mode. The [earlier visual review](../editor-experience.md) documents bidirectional punctuation and font limitations.

No physical-keyboard participant observations or screen-reader speech, focus or pronunciation results were collected. The [study](../editor-study.md) stays pending. Independent review is separate.

### Publication

All distribution channels remain on hold. The [per-client decisions](../install/06-clients.md#distribution-decisions) separate Microsoft Marketplace, Open VSX, Zed and individual editor registries. Verify publisher enrollment, name ownership, license and dependency rights, registry terms and explicit owner approval for each channel before submitting. Private test packages confer no marketplace rights.
