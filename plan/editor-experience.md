# Writing Jaba in everyday editors

[Plan](../PLAN.md) · [Developer tools](developer-tools.md) · [Input](input.md) · [Diagnostics](diagnostics.md) · [Practice](https://hassanraza-ai.github.io/jaba/playground/)

**Approved for implementation after v0.6.0.** Someone with a Latin keyboard should be able to write their first Pashto program in five minutes, correct a mistake in place and take the same file from a browser to any editor. An experienced developer should be able to navigate and change a multi-module project confidently. Keep the terminal usable at every stage.

## What works today

| Status | Experience | Evidence or limitation |
| --- | --- | --- |
| Available in v0.6.0 | Save ordinary UTF-8 `.jaba` files. Compose with `jaba walika` or type Pashto directly. Build, test and debug from the terminal. | [Keyboard walkthrough](../docs/input.md), [commands and examples](../docs/development.md) |
| Available in v0.6.0 | `jaba khidmatgar` or `jaba خدمتګار` serves the Language Server Protocol (LSP) over standard input and output. | [Server](../crates/jaba/src/server.rs) and [protocol tests](../tests/lsp.py). Full-document updates, diagnostics, Roman completion, definitions and formatting work. Local scope is approximated from tokens. |
| Available to build locally | The [VS Code extension](../editors/vscode/README.md) starts the server, offers Pashto input, runs terminal tasks and bridges the debugger. | Use the matching development compiler. No marketplace upload. |
| Developed on main | [EditorConfig](../.editorconfig) sets UTF-8, spaces, four-space indentation and final newlines for Jaba files. | Applies in editors with EditorConfig support. Preserve existing line endings. |
| Developed on main | [Browser workspace](https://hassanraza-ai.github.io/jaba/playground/) with 15 exercises, a blank program, multi-file editing, checking, running, stepping, hints, drafts and ZIP export. | [Language and solution checks](../tests/practice.mjs), [browser scenarios](../tests/playground.py) and [native handoff](../.devcontainer/devcontainer.json). The native handoff needs a separate environment. |

## Implementation record

| Stage | Status | Evidence and remaining checks |
| --- | --- | --- |
| E1 | Automated setup checks passed on Linux | [Setup cards](../editors/vscode/README.md), [path checks](../tests/editor-paths.js) and [generated assets](../scripts/editor_assets.py). Nested roots, spaces and missing executables tested on Linux. Tree-sitter lexical and bracket grouping tested. Richer structural parsing remains experimental. The [offline doctor](../scripts/editor_doctor.py) passed redaction, path and startup checks. |
| E2 | Input implemented, human review pending | Completion lists show up to 16 items, prioritize an exact local or Roman hint and exclude closed indentation blocks. A legacy array response remains available. Private extension 0.6.2 adds one-line examples and single-undo multi-selection insertion with stale selection checks. [Both Linux hosts](https://github.com/hassanraza-ai/jaba/actions/runs/52762825030/job/163307642259) passed cancellation, stale selection and two-selection undo with a simulated menu choice and real editor buffers. First-run keyboard guide, searchable dictionary with offline meanings, logical character order and seven snippets. All defaults checked by the compiler. Test IMEs, accessibility and other clients separately. |
| E3 | Compiler-backed assistance and indexing developed | [108 Linux LSP interactions](../tests/lsp.py) passed locally. The compiler tracks local bindings, reads and ordinary assignments. The server supports versioned changes, local references, inferred scalar types, checked local and cross-module rename with explicit aliases preserved, signature hints, symbols in open and imported files, semantic declarations, selection formatting and validated J1001 fixes. Versioned diagnostics, cancellation of queued or superseded responses, related locations and parameter hints are implemented. [Cancellation and recovery](../tests/editor-cancellation.py) passed on debug and release builds. Long-running compiler calls finish internally before discarding a cancelled result. Local rename now checks borrowed variables, interpolation and unsaved imported modules against a fresh compiler index. Generic calls support unfinished argument lists and skip nested and quoted commas. Public parameter changes are withheld. Hover shows generic type parameters and signatures. J3001 links to the move and J3006 links the conflict to both borrow origin and later use. Definitions, references, hover and checked rename now resolve type parameters in their function and record fields by receiver type, including named constructor arguments and unsaved imports. Field rename is withheld when generic templates could hide reads. The protocol suite verified a two-file rename with three edits, including matching versions, and unrelated same-name fields stayed unchanged. |
| E4 | Eight Linux clients exercised, manual review open | [Install, forced reinstall and removal](https://github.com/hassanraza-ai/jaba/actions/runs/52759595054/job/163296652787) passed with temporary Linux profiles in VS Code 1.102.3 and VSCodium 1.143.17232. [Both Linux clients upgraded](https://github.com/hassanraza-ai/jaba/actions/runs/52760684399/job/163300343561) from the 0.6.0 extension at 9a7a33d to private extension 0.6.1. [Emacs with Eglot](https://github.com/hassanraza-ai/jaba/actions/runs/52760684399/job/163300343126) placed a real diagnostic on the Pashto typo following an emoji. [VS Code and VSCodium](https://github.com/hassanraza-ai/jaba/actions/runs/52758533272) passed the initial editor fixture. [VS Code 1.102.3 on Ubuntu](https://github.com/hassanraza-ai/jaba/actions/runs/52757068897) passed activation, diagnostics, completion and formatting. [Client recipes](../editors/README.md) available. [Neovim 0.11.5](../tests/neovim.lua) passed diagnosis, repair, formatting, lossless save and reopen, copying a combining mark and emoji, undo and byte-column checks. [Helix 25.07.1](../tests/helix.py) displayed J1001 and formatted and saved the file. [Emacs mode setup and Zed build](https://github.com/hassanraza-ai/jaba/actions/runs/52757800945) passed on Ubuntu. Tree-sitter 0.25.10 parsed the top-level examples. The [Vim quickfix test](../tests/vim.vim) caught a scalar-column versus byte-column mismatch. Neovim compatibility mode now jumps to the correct Pashto name after a combining mark and emoji and clears the diagnostic on repair. [Native Vim CI](https://github.com/hassanraza-ai/jaba/actions/runs/52901391688/job/163776773628) also passed the quickfix test on Ubuntu. [Sublime Text 4215](https://github.com/hassanraza-ai/jaba/actions/runs/52902197712/job/163779389280) on Ubuntu loaded the actual LSP package and placed J1001 at the expected UTF-16 position following an emoji. The [test](../tests/sublime/test_input.py) checked the erroneous Pashto token and the syntax selector. Zed 1.33.0 rejected the raw wasm32-wasip1 module. A direct wasm32-wasip2 build passed [the Zed host test](../tests/zed.sh) under Xvfb on Ubuntu 24.04 with Mesa. The graphical host started the compiler and received J1001 at UTF-16 offsets 10 through 13 on the second line. The [Ubuntu CI host test](https://github.com/hassanraza-ai/jaba/actions/runs/52902784217/job/163781321712) passed with a disposable trusted profile and a generated source file. |
| E5 | Task and debug support verified on Linux | Explicit save prompt, build, documentation and task termination commands added. [Inline debug adapter](../editors/vscode/debug.js) developed. [Native DAP checks](../tests/debug-adapter.js) passed with a single file and across module imports. Terminal debugger checks also passed. [Two independent native debugger sessions](../tests/editor-stop.js) passed stop and surviving output checks in a Pashto path. [VS Code and VSCodium](https://github.com/hassanraza-ai/jaba/actions/runs/52761029704/job/163301520705) passed with a forbidden workspace compiler override, failed and successful check exit codes and REPL termination. [Both Linux hosts passed offline](https://github.com/hassanraza-ai/jaba/actions/runs/52762324317/job/163305936495) with a failed-build location, school execution, stepping into an import and reading locals. The [network namespace](../scripts/editor-offline.sh) had loopback only during editor and package lifecycle tests. Project test and API documentation commands passed on the CLI and [inside both Linux hosts](https://github.com/hassanraza-ai/jaba/actions/runs/52762825030/job/163307642259), including generation of jaba-api/index.html. |

Run `node tests/editor-paths.js` and `python3 scripts/editor_assets.py --check --cli /absolute/path/to/jaba` from the repository root.
 Check a stage off only when its exit tests and instructions are in the repository. Record editor versions, operating systems, failures and any remaining gaps in each review.

## Hands-on verification

The [expanded VS Code and VSCodium fixture](https://github.com/hassanraza-ai/jaba/actions/runs/52758841704) tested typed completion data, undo, literals, comments, an emoji, Pashto digits, save and reopen, and server restart on Linux. [Participant study and accessibility worksheet](editor-study.md) awaits volunteers. The evidence below distinguishes automation from human observations.

## Remaining acceptance work

- The [study](editor-study.md) has zero recorded participants. Five consenting Pakistani Pashto speakers are needed, including two beginners, with both keyboard types represented. The timed greeting, typo repair, real IME and screen reader checks require participants. No one has been contacted.
- Visual acceptance is outstanding for joined text, punctuation, font fallback and cursor order across real input methods. The automated high-contrast and Unicode tests verify settings and file integrity only.
- JetBrains external tools have no interactive test result in this environment. Zed and Sublime host tests checked the protocol and application integration. Visual review and user installation remain separate. Windows and macOS CLI checks do not cover these GUI combinations.

## First session to design for

1. Open [a blank program](https://hassanraza-ai.github.io/jaba/playground/#blank) or create `salam.jaba` in an editor. The VS Code typing guide offers direct Pashto, Roman suggestions and a brief keyboard guide. Allow dismissal and reopening.
2. Type `walika`. Accept `وليکه` with Tab in the playground or the editor's completion command. Type `("Jaba")`. Run and see `Jaba`. Undo the conversion and repeat with a Pashto keyboard. Both routes must save the same keyword.
3. Try the following two lines. Use the location and suggestion for J1001 to change `نام` to `نوم`. The corrected program prints `حسن`.

```text
نوم = "حسن"
وليکه(نام)
```

4. Save the source. Run `jaba wagora salam.jaba` and `jaba wachalawa salam.jaba` from the same directory. Open the saved file in a second editor. Check punctuation, logical order and output.
5. Open [Two modules](https://hassanraza-ai.github.io/jaba/playground/#school). Raise the cap to 25, export the project, check it locally and confirm the two results are 18 and 22.

## E1 · A common editing contract

- [x] Publish a short setup card for a loose file and a project. Check `jaba --version`, choose an explicit trusted compiler path or the installed one on PATH, and show the resolved path. Offer a copyable terminal command if detection fails. Keep editing available without the server.
- [x] Use the settings below as the common contract. Map them to each client's native settings and provide a command to inspect the selected root, server version, capabilities and last error. Send logs to stderr. Strip source and user paths from diagnostic bundles by default.

| Setting | Value |
| --- | --- |
| Language ID and file pattern | `jaba`, `*.jaba` |
| Server command and arguments | `jaba` with one argument `khidmatgar`, stdio transport |
| Project root | Nearest parent containing `jaba.toml` within the trusted workspace. Fall back to single-file mode. |
| Editing | UTF-8, four spaces per block, preserve CRLF or LF, no implicit transliteration on save |
| Defaults | Diagnostics on edit, formatting on request, explicit run and test actions, no automatic dependency fetch |

- [x] Derive keyword, type and builtin lists from compiler definitions and the [Roman dictionary](../crates/input/src/words.txt). Generate a TextMate grammar and shared snippet fixtures. Test a Tree-sitter grammar for editors that need structural selection and folding. Keep incomplete files readable during typing. Use the compiler to decide validity.
- [x] Test opening, saving and reopening files in paths with spaces and Pashto names. Check folders with two manifests, no manifest, a missing executable, an incompatible version and a server restart. One broken project must leave the other usable.

The doctor rejected a non-Jaba executable. The protocol test opened a file over 4 MiB, received J6201 and recovered via full synchronization without losing another document. An invalid nested manifest did not interrupt imported definition lookup in a healthy project. Clean profiles opened the loose file and nested school project in both Linux hosts with external networking disabled. The consented human first-run study remains open.

**Exit test** — A clean machine can complete the first session offline after installation. No opening, checking or formatting action runs project code, installs a package or contacts a service.

## E2 · Pashto input and readable layout

The [one-line examples](../crates/input/src/examples.txt) cover every current Roman hint. The scanner verifies syntax at the token level and the asset check verifies inclusion of the intended word. Some lines are fragments for use inside a program. Complete snippet expansions are separately checked with the compiler. No new aliases were introduced.

- [x] Offer a short ranked list with the Roman hint, canonical Pashto spelling, meaning and a one-line example. Prefer an exact hint or in-scope name. Show alternatives for ambiguous hints. Keep ordinary Latin identifiers valid. Add new spellings through review by Pakistani Pashto speakers, with a fixture for every alias.
- [x] Accept only the selected token. Escape dismisses, one Undo restores the original and Tab indents when completion is inactive. Support the editor's native invocation shortcut and a searchable command for people who cannot rebind Tab. Respect selections and multiple cursors. Suppress browser completion during composition. Disable automatic suggestions inside strings and comments. Allow deliberate dictionary insertion there. Never rewrite a pasted document.
- [ ] Verify active input method composition on physical keyboards with participants.
- [ ] Show code in logical indentation order with correctly joined Pashto runs, legible punctuation, matching brackets and an optional token-order view. Display invisible direction controls explicitly. Layout annotations stay outside saved text. Preserve combining marks, original spelling, digit families and quoted bytes. Follow compiler normalization rules for lookup. Never normalize an entire buffer on save.
- [x] Test Pashto digits, Western digits, Arabic and ASCII commas, nested calls, quoted interpolation, emoji before an error, diacritics and mixed script identifiers. Verify selection, copy, Undo and cursor positions against bytes on disk. Include keyboard-only use, large text and high contrast.
- [ ] Check screen reader announcements, pronunciation and focus recovery with a screen reader user.

**Input evidence** — The [shared program](../tests/editor-input.jaba) combines both digit and comma families, a combining mark, interpolation, nested calls, an emoji and a Roman hint inside a comment. The terminal composer saved the original bytes and the native program printed two lines. Chromium produced the same output and downloaded the original bytes. Helix and Neovim preserved the fixture, as did the Vim adapter in compatibility mode. [Emacs and Vim 9.1](https://github.com/hassanraza-ai/jaba/actions/runs/52901554467/job/163777313919) also passed the round trip. [VS Code and VSCodium](https://github.com/hassanraza-ai/jaba/actions/runs/52901554467/job/163777314391) verified high contrast, 26 px text and accessibility support while running the fixture offline. Verifying these settings does not establish legibility, correct IME composition or screen reader announcements. The [consented study](editor-study.md) remains necessary.

[Keyboard checks passed in VS Code and VSCodium](https://github.com/hassanraza-ai/jaba/actions/runs/52902043443/job/163778889422). The [host test](../tests/editor.js) now invokes Ctrl+Space, Escape, Tab and Ctrl+Z on the disposable X11 display. It checks that only the token at the caret changes, the Roman text in a comment survives, one Undo restores the line and an idle Tab indents four spaces. Physical keyboard and IME testing remain separate.

Zed 1.33.0 on Ubuntu 24.04 saved the shared fixture with a one-character edit, then restored its original bytes on Undo and Save. At 28 px, Pashto letters joined and the J1001 underline covered the typo. The hand glyph was missing until Noto Color Emoji was installed. The trailing comment appeared on the left, and nested brackets followed the RTL text. This is a visual ordering limitation. [Setup notes](../editors/README.md) describe the font fix. The [Sublime test](../tests/sublime/test_input.py) also exercises the shared file through insert, save, undo and save.

[Chromium regression checks](../tests/playground.py) caught Undo removing the entire Roman hint. The editor now separates conversion from typing in its history. A single Undo restores `walika` after either immediate Tab or menu acceptance. Escape dismisses suggestions and the next Tab indents. With the menu closed, Escape then Tab moves focus out. Simulated Chromium composition from `walika` to `وليکه` left the popup hidden. All 15 lessons, 72 WebAssembly cases and exercise solutions passed locally. These checks cover the repository build. The public site has a separate release process.

The terminal composer converts an explicitly confirmed hint even inside quotes. Normal editor completion stays silent in comments and strings. The VS Code dictionary permits intentional insertion there. The browser keeps quoted Roman text unchanged on ordinary typing.

**Exit test** — A common input fixture suite passes in the terminal, browser and each supported editor, with differences in explicit conversion inside quotes documented. The 160 dictionary rows are checked automatically for drift. Each snippet compiles after filling its placeholders.

## E3 · Understand and correct code

**Verification** — The shadowing fixture changes the two inner occurrences and leaves the outer name and comment alone. The server rejects a name collision, suppresses suggestions in strings and comments and ignores stale changes. UTF-8, UTF-16 and UTF-32 negotiated sessions passed incremental typo repair, semantic token length and definition tests after emoji with CRLF. UTF-16 remains the fallback. Offsets inside a multibyte character or surrogate pair are rejected. The server accepts incremental edits and rechecks the affected project. It does not yet incrementally parse subtrees. A change now triggers one compiler pass per affected project for all open imported files. A two-buffer test verified an unsaved module error and recovery after close. [Module caching](../crates/project/src/modules.rs) reuses scans for unchanged text and syntax trees when linked names, documentation and positions still match. Its regression test compares the warm and cold trees, changes one import, shifts the following module and removes an export. Linking and type checking still run across the graph so an upstream type change reaches every caller. The cache is limited to 256 entries, 100,000 tokens and 4 MiB of source, and clears when the last document closes. The compiler checks a candidate fix before it is offered. Review edits before applying them. For large edits, full-document updates remain supported.


- [x] Build a compiler-backed index of definitions, references, scopes, signatures and inferred types. Preserve stable locations for unsaved buffers. Resolve shadowing, module aliases, generic parameters, fields and visibility before offering rename. Invalidate only affected imports after edits.
- [x] Convert compiler byte spans to negotiated LSP positions, defaulting to UTF-16. Track document versions and cancel superseded requests. Reject edits for stale documents. Check malformed files incrementally and fall back to full synchronization for older clients.
- [x] Add hover help, signature help, parameter hints, document symbols, workspace search and semantic highlighting. Explain ownership with links between a move, a borrow and the later use. Offer examples from the installed reference with optional English glosses.
- [x] Show the Pashto error, exact location, Jaba code, cause and suggested repair together. For a unique typo, preview a one-token change. For ambiguous names, list choices. Never silently insert a copy or change ownership. Validate changes in memory and allow one-step Undo. Refuse unsafe renames, collisions and edits outside the workspace.
- [x] Add templates for `kar_oka`, `ka` with `gani`, loops, `jorka`, `wagora`, result handling and tests. Show the expansion before insertion and indent relative to the current block. Add format selection and an opt-in format-on-save after proving idempotence.

**Exit test** — Compare diagnostics and ranges with the CLI, including imported files. Rename a shadowed local without touching the outer name, comments or strings. A second format makes no changes. Undo restores exact contents.

For format on save, set `editor.formatOnSave` inside the user's `[jaba]` settings. The default remains manual. The [tooling suite](../tests/tools.py) checks repeated formatting.

## E4 · Integration order

Each editor gets a copyable setup guide, tested minimum version, removal instructions and one troubleshooting page. Integrations use E1 immediately and enable E2 and E3 features as the server advertises them.

| Order | Editors | Deliverable and proof |
| --- | --- | --- |
| 1 | VS Code and VSCodium | Package a versioned VSIX, grammar, snippets, accessible commands and trusted-folder controls. Test installation, update, restart and removal separately on both clients. |
| 2 | Neovim and Helix | Supply file detection, server registration, root selection, formatting and completion recipes. Test in a clean profile without a plugin manager. |
| 3 | Emacs and Sublime Text | Provide an Eglot association and a Sublime LSP client configuration with syntax files. Verify diagnostics and UTF-16 positions on mixed text. |
| 4 | Zed and JetBrains IDEs | Prototype a Zed language extension and check LSP availability by JetBrains product and edition before choosing an adapter. Publish only tested combinations. |
| All stages | Vim, basic GUI editors and terminals | Document UTF-8 settings, the input helper, an external check command and terminal build, run and test recipes. Test with every optional component disabled. |

## E5 · Run, test and debug

The [restricted activation check](../tests/editor-trust.js) verifies the manifest and simulates a restricted workspace. No compiler setting is read and no process is started during that activation. The real hosts ignored a workspace override. On Linux, the LSP fixture rejected an import symlink to an external file with J6017 and excluded its symbols from search. Windows symlink testing and visual inspection of Restricted Mode remain open.

- [x] Distinguish active file, saved project and unsaved changes. Show the working directory, arguments, input and target. Ask before saving dirty files for execution. Launch the executable with an argument vector, preserving spaces and Unicode. Never assemble an untrusted shell command.
- [x] Connect check, build, run, stop, tests, REPL and local API docs to the CLI. Parse diagnostics into navigable results. Stream output and preserve exit status. Ensure Stop ends the launched process tree without affecting another project.
- [x] Add a Debug Adapter Protocol bridge to the terminal debugger. Test line breakpoints, step in, step over, continue, stack frames and Pashto locals across imports. Disable unsupported commands and explain why. Keep the terminal route documented.
- [x] Treat project execution, foreign code, package retrieval and debugger launch as explicit trusted actions. Disable project-provided executable overrides by default. Keep language analysis local, cap indexing and follow no symlink outside a trusted root.

**Exit test** — Run, stop and debug the school example from a path containing spaces. A malicious project setting cannot run a command on open. A failed build navigates to its source. An untrusted folder retains plain editing.

## Web practice and native parity

**Delivered baseline.** The [practice editor](../playground/editor.js) and [worker](../playground/site/worker.js) load local assets. The worker executes checked Jaba instructions in WebAssembly with no host imports. Editable files and standard input stay in browser storage when available. A lesson URL identifies the exercise only. Download generated data separately before rerunning. See the [resource limits and ZIP instructions](../docs/development.md).

**Native path.** Use **Native tools** to download `practice.zip`. Open it locally or transfer it manually to a trusted Linux environment. The optional [Codespaces launcher](https://codespaces.new/hassanraza-ai/jaba) uses a [container setup](../.devcontainer/Dockerfile) with Clang and the checksum-pinned v0.6.0 CLI. Native builds, tasks, system calls, packages, networking, SQLite and foreign libraries require this separate path. Devices and additional providers depend on the host. Review [GitHub’s quick-create flow](https://docs.github.com/en/codespaces/setting-up-your-project-for-codespaces/setting-up-your-repository/facilitating-quick-creation-and-resumption-of-codespaces) and [usage and billing](https://docs.github.com/en/codespaces/about-codespaces/what-are-codespaces) before creating a Codespace.

- [ ] Add a feature matrix generated from the runtime catalog. Every new operation needs an execution fixture or a named native-only reason. Compare expected results, errors and locations against the release compiler. Keep sandbox limits visible.
- [ ] Add a Pashto-first interface switch, speaker-reviewed exercise translations, touch completion and accessible keyboard hints. Test Android and iOS keyboards, Firefox and Safari in addition to Chromium.
- [ ] Add safe project re-import. Reject absolute paths, traversal, duplicate names and oversized decompressed files before previewing a replacement. Add versioned offline caching with explicit update and clear controls.
- [ ] Evaluate full native sessions inside the practice interface only after defining per-user isolation, authentication, quotas, teardown, cost limits and data retention. Keep the static practice path free of sign-in. Never put credentials in the site or upload a draft automatically.

## Measured performance

[Benchmark](../tests/editor_benchmark.py) on Linux x86-64, Ubuntu 24.04 container, AMD EPYC 9V74, release compiler at 3419cc8. One open entry imported 19 modules of 500 lines each. After five warmups, 100 full-buffer changes gave p95 **86.99 ms** for diagnostics and **11.71 ms** for completion, measured across stdio including response decoding. This run met both latency targets. A repeat after adding parameter hints and cancellation gave 60.50 ms and 11.86 ms respectively. Resident memory was 13,820 KiB before and 14,528 KiB after 20 close and reopen cycles. After imported-local and signature changes the release run measured 36.75 ms for diagnostics, 6.51 ms for completion and 14,676 KiB both before and after 20 reopens. After ranking changes, diagnostics and completion measured 81.73 ms and 2.57 ms with 15,188 KiB before and 15,052 KiB after reopens. After indexing fields, the release run measured 39.59 ms and 1.49 ms, with 14,480 KiB before and 14,560 KiB after reopens. With module caching the same benchmark measured 21.76 ms and 0.96 ms. Retaining parsed modules increased resident usage to 29,240 KiB before and 29,312 KiB after 20 reopens. Longer runs are needed to identify sustained growth.

## Offline preview and rollback

The [9057ff4 development preview](https://github.com/hassanraza-ai/jaba/commit/9057ff40d4195ee43d46363921f071fc18457e16) bundles extension 0.6.2 and the matching compiler. SHA-256 for the private Ubuntu x86-64 archive is `e32437d6bf44b9beb80308c5bb23411f7a75c369d8d8756397d5afa0626ec6d5`. Packaging passed 108 LSP interactions, cancellation, both debugger fixtures, independent termination and sample execution. [Linux](https://github.com/hassanraza-ai/jaba/actions/runs/52763225336), [Windows and macOS](https://github.com/hassanraza-ai/jaba/actions/runs/52763225399), [editor hosts](https://github.com/hassanraza-ai/jaba/actions/runs/52763225522), [offline documentation](https://github.com/hassanraza-ai/jaba/actions/runs/52763225386) and [browser](https://github.com/hassanraza-ai/jaba/actions/runs/52763225696) all passed. This archive predates the module cache and Vim quickfix correction.

The [304b134 preview](https://github.com/hassanraza-ai/jaba/commit/304b134ff3b9edec0758dda6cbd0ef4e7dbc3d0b) pairs private extension 0.6.1 with the development compiler reporting 0.6.0. The compiler bundled here includes newer functionality than the tagged release. The archive `jaba-editor-preview-304b134-ubuntu-x86_64.tar.gz` was shared privately. SHA-256 for that build is `3c79360550dcf9594d151eb9fd056c18b10e95ee2c360663ab7c61f2f9295530`. A fresh Ubuntu 24.04 container with networking disabled verified the three packaged checksums, checked the sample, diagnosed J1001 and accepted the correction in a Pashto filename containing a space. The build host with Clang 18 separately passed execution, both debugger fixtures, independent stop, startup, cancellation and 68 LSP interactions. [VS Code and VSCodium](https://github.com/hassanraza-ai/jaba/actions/runs/52761452036/job/163302957472) passed host and upgrade tests at this revision. A later revision passed automated offline host checks. Human first-use observations remain open.

The preview at [8f98d7a](https://github.com/hassanraza-ai/jaba/commit/8f98d7ad6e80071b32fff30712ad96c09be66fb3) passed [Linux conformance](https://github.com/hassanraza-ai/jaba/actions/runs/52758841775) and [browser regression checks](https://github.com/hassanraza-ai/jaba/actions/runs/52758841741). [Windows x64 and Intel macOS](https://github.com/hassanraza-ai/jaba/actions/runs/52758841747) also passed CLI and LSP checks at 8f98d7a. Check each revision separately before claiming desktop compatibility.

The cache revision c395f10 passed [Windows and Intel macOS](https://github.com/hassanraza-ai/jaba/actions/runs/52901391712), [Linux](https://github.com/hassanraza-ai/jaba/actions/runs/52901391689) and [browser regression tests](https://github.com/hassanraza-ai/jaba/actions/runs/52901391778). The shared-input revision 91b35ba passed [browser download and execution](https://github.com/hassanraza-ai/jaba/actions/runs/52901554433) and [Linux conformance](https://github.com/hassanraza-ai/jaba/actions/runs/52901554388).

The [6e533d1 archive](https://github.com/hassanraza-ai/jaba/commit/6e533d142cad0f4473dbe7813eae9d7a59cfee11) includes the import cache, Vim correction and extension 0.6.2. SHA-256 for `jaba-editor-preview-6e533d1-ubuntu-x86_64.tar.gz` is `b8a1fe59c9121fa6cd1b769081eb9e13c57d9ad4946b2edf9f5fc94874f3f6b9`. In an isolated container without a network route the extracted compiler checked the mixed-script fixture and the school project. The expanded archive includes startup instructions, personal configurations for five additional clients, the redacted diagnostic tool, dictionary examples, the shared input fixture and the two-module school project. Packaging checks the VSIX scripts and JSON against the source checkout. A clean extraction verified 363 files, printed the greeting and 19, then ran the school project and its test. The Sublime setup remains experimental.

The [private packaging script](../scripts/editor-preview.sh) assembles a Linux x86-64 archive from a clean checkout. Install Node.js 22 or newer, @vscode/vsce 3.6.2, Clang 18 and the repository build prerequisites. Prepare dependencies with `cargo fetch --locked` and `npm ci --prefix editors/vscode --ignore-scripts` before working offline. Run `scripts/editor-preview.sh` and keep the printed archive checksum. Packaging runs the editor checks, collects dependency notices and includes the matching native runtime. In separate build jobs, set `JABA_REVISION` to the verified source commit and `JABA_VSIX` to the package built from that revision.

Extract into a new folder and follow START.txt. Keep a previous working toolchain in its own folder. To roll back, remove the test VSIX, reinstall your previous package and restore the old compiler path. Do not mix runtime versions. No public marketplace release is part of this preview.

## Verification and release gates

| Gate | Proposed acceptance criteria |
| --- | --- |
| Correctness | Run [LSP checks](../tests/lsp.py), native fixtures, browser fixtures and every exercise solution. Verify exports with the released CLI. No silent changes to literals, names or line endings. |
| Performance | Record machine and versions. Over 100 warm edits in a 20-file, 10,000-line project, target p95 below 100 ms for completion and 500 ms for diagnostics. Check cancellation and memory after repeated file changes. Publish measured results before claiming support. |
| Portability | Run automated checks on Ubuntu x86-64, Windows x64 and Intel macOS. Record each client and OS combination as passed, failed or untested. Track other architectures separately. |
| Usability | Observe at least five Pakistani Pashto speakers, including two new programmers and users of both keyboard types. Target four independent first runs within five minutes and four successful typo repairs. Record consented findings without storing their code. |
| Distribution | Publish versioned setup instructions, compatible server versions, checksums, dependency notices and rollback guidance. Verify installation offline from a local package. Seek approval before any marketplace publication or paid hosting. |

**Next verification** — Run the first-session study, check assistive technologies and verify remaining editor combinations. Continue testing rename coverage and project isolation. Keep separate changelog entries for compiler releases, editor packages and changes to the live practice site.
