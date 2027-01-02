# P8 · Editor and debugger experience

[Roadmap](README.md) · [Capability matrix and test record](p8-results.md) · [Editor plan](../editor-experience.md) · [Client matrix](../install/06-clients.md)

**In progress for v0.16.** Use P2 tool discovery, P5 input behavior and P7 workspaces. Keep terminal workflows independent of plugins.

- [x] Publish a tested version and capability matrix for VS Code, VSCodium, Neovim, Vim, Helix, Emacs, Sublime Text, Zed and JetBrains products. Distinguish syntax, external tools, LSP, debugging and full project support.
- [ ] Verify one compiler path and matching diagnostics from a fresh terminal, desktop launch and restricted workspace. Rehearse missing, incompatible and conflicting installations. Preserve user configuration through setup, update, disconnect and removal.
- [x] Exercise explicit Roman conversion, Pashto completion, mixed-direction selections, Unicode positions, formatting, rename, navigation, typo repair and undo. Compare the edited bytes with CLI output. Never run project code on file open.
- [x] Test breakpoints in imported modules, stepping, frames, values, errors, cancel, restart and process cleanup. Verify offline package installation and removal without requiring development tools.
- [x] Keep publisher enrollment, rights and marketplace approval separate per client. Record actual keyboard and screen-reader evidence separately. The [participant study](../editor-study.md) remains pending by owner direction.

## First checkpoint

At 2aa77d0 the inline adapter rejected Restart. Private extension 0.6.5 adds restart and cancellation. The [lifetime fixture](../../tests/editor-restart.js), independent Stop, imported breakpoints and stepping passed locally with the P7 Ubuntu compiler. Setup, profile recovery, 144 LSP messages, 166 dictionary entries and 11 repair cases passed. Next verify the packaged extension in both hosts and record client-specific limits.

## Locked project checkpoint

The local VS Code host passed [CLI comparisons and edit recovery](../../tests/editor.js) with the private VSIX at 80afd5d. Neovim 0.11.5 and Helix 25.07.1 passed [live client tests](../../tests/clients.sh). The [language server suite](../../tests/lsp.py) now seeds the package client, disconnects the registry, checks a bad unsaved call and its repair, and verifies unchanged source and lock bytes. All 151 messages passed on Ubuntu. The [queued cancellation check](../../tests/editor-cancellation.py) also passed.

## Profile checkpoint

Both local Linux hosts installed 0.6.0, upgraded to 0.6.5, reinstalled it and removed it. [Settings comparisons](../../scripts/editor-lifecycle.sh) passed after each operation with npm, standalone Node, Rust and Cargo absent from PATH. The [Vim, Emacs and Zed run](https://github.com/hassanraza-ai/jaba/actions/runs/53306182502/job/165082843076) passed.


## Host evidence

[Private extension CI](https://github.com/hassanraza-ai/jaba/actions/runs/53306182502) passed on both graphical hosts. The [offline guide](../../docs/development.md#check-the-terminal-and-editor-agree) includes a local capability table. All 11 pages, 15 runnable lessons and both viewport checks passed. JetBrains product integration, physical keyboards, screen-reader user feedback, participant testing and publication remain outside the verified claims. The matrix records the evidence for each.

## Cross-platform repair in progress

The [Apple Silicon job](https://github.com/hassanraza-ai/jaba/actions/runs/53306378743/job/165083461925) found J6023 during package setup. Python 3.15 removed `PureWindowsPath.is_reserved`. Verify its replacement on both Python API generations before closing the project check.
