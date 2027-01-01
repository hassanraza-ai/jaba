# I6 · Editor packages and compatibility

[Programme](README.md) · [Coordination](../to-1.0.md)

Reuse scripts/editor_bundle.py, the tested private VSIX and existing adapters. Keep extensions independent of the compiler and support users without an extension.

## Acceptance

- [ ] Validate offline VS Code and VSCodium installation without npm on the learner machine. Include version checks, diagnostics, launch, project commands and removal. Verify contents against tracked sources and third-party notices.
- [ ] Provide reversible Neovim, Vim, Helix, Emacs and Sublime setup. Ship a compatible Zed component when allowed. Keep JetBrains external tools available and validate native LSP support by product before promising a plugin.
- [ ] Record separate publisher identity, license and approval for VS Marketplace, Open VSX and each client registry. Preserve a direct offline package option and document unsupported combinations.
