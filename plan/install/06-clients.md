# I6 · Editor packages and compatibility

[Programme](README.md) · [Coordination](../to-1.0.md)

Reuse scripts/editor_bundle.py, the tested private VSIX and existing adapters. Keep extensions independent of the compiler and support users without an extension.

## Acceptance

- [x] Validate offline VS Code and VSCodium installation without npm on the learner machine. Include version checks, diagnostics, launch, project commands and removal. Verify contents against tracked sources and third-party notices.
- [x] Provide reversible Neovim, Vim, Helix, Emacs and Sublime setup, a private offline Zed component and JetBrains External Tools instructions.
- [ ] Verify the exact JetBrains product, edition and native LSP API before claiming plugin support. Distribute the Zed component only after rights review and approval.
- [ ] Record separate publisher identity, license and approval for VS Marketplace, Open VSX and each client registry. Preserve a direct offline package option and document unsupported combinations.

## Private adapters

- `scripts/editor_bundle.py` verified the 0.6.4 private VSIX and source bundle at daa31a5. The local inventory included 38 files and eight dependency notices. The private build has no marketplace approval.
- [x] Real Linux Helix 25.07.1 and Neovim 0.11.5 loaded connections written by the development CLI. `sh tests/clients.sh` passed J1001 diagnostics, formatting, Unicode file editing, Neovim repair and removal. The Helix LSP worked. Additional highlighting, text object and indentation queries are unavailable.

- [x] [Private editor CI on daa31a5](https://github.com/hassanraza-ai/jaba/actions/runs/53088404143) passed on Linux, including VS Code, VSCodium and the separate client job. This is testing only.

- [x] [Extension lifecycle at f1941b9](https://github.com/hassanraza-ai/jaba/actions/runs/53106443172/job/164450589701) exercised VS Code 1.102.3 and VSCodium 1.143.17232 on Linux with external networking disabled. The build uses npm. The installed VSIX is self-contained and the client installs it from a file. Both hosts passed keyboard completion, undo, project debugging, build diagnostics, restricted editing, upgrade from 0.6.0, reinstall and removal. [Additional clients](https://github.com/hassanraza-ai/jaba/actions/runs/53106443172/job/164450589936) passed Vim, Emacs and Zed 1.33.0 checks. No new proprietary IDE compatibility is inferred.

- [x] Added Emacs and Sublime Text to the same native reversible setup used for Neovim, Vim and Helix. The Ubuntu fixture covers five clients, an existing file, an edited file, repeat connection and dangling links. Emacs activation is explicit. Sublime syntax is active after restart and language-server settings remain a reviewable example. No existing startup file is edited automatically.

See the [P8 client matrix](../production/p8-results.md) for the private 0.6.5 results and evidence by client.

### Distribution decisions

| Client or channel | Identity and current path | Decision needed |
| --- | --- | --- |
| VS Code Marketplace | Private `hassanraza-ai.jaba-pashto` 0.6.5 VSIX | Verify publisher access, check Apache-2.0 metadata, review third-party notices and approve publication |
| Open VSX and VSCodium | Same offline VSIX. No namespace verified | Verify namespace and registry terms independently |
| Zed | Local development extension and host test, no registry submission | Review component rights, extension repository identity and host version |
| Neovim, Vim, Helix, Emacs, Sublime | User-level source adapters. No package registry authentication used | Any future registry requires its own maintainer identity, license and approval |
| IntelliJ IDEA and PyCharm | Manual [External Tools](../../editors/README.md) only | Check exact product, edition, LSP API and version before claiming plugin support |

The owner selected Apache-2.0 for original Jaba material in beta 2. The account used for GitHub commits gives no authority over these registries. Use local, trusted test artifacts only.

- [x] Built the [offline Zed component](../../editors/README.md#private-offline-zed-component) with the locked wasm32-wasip2 target at 2033bf0. The local private manifest SHA-256 was `c8aece406b77145969d0e0842ac430646ea74554801878cd284d9774350829b0`. Verification passed and a substituted component failed. Of 90 dependency records, 11 supplied license identifiers without separate top-level notice files under the collected names. The bundle reports those missing texts explicitly. Obtain and review the required notices and project license before distributing anything publicly. The host fixture now loads the verified component and removes the disposable profile.

- [x] Resolved the 11 missing texts from the [three locked upstream repositories](../../scripts/zed-notices/README.md). The rebuilt local inventory includes notice files for all 90 dependencies. All four distinct packaged files matched the upstream Git blob IDs. The new private manifest hash was `1b5f26cba571fe12604e6f18aba5194fba5bfadcab1eadbd68b30e1d8c398169` in the local test on 6503756 with this notice update. A new dependency revision without notices stops the build. This covers the locked dependency inventory only. Registry approval remains separate.

- [x] On f8fb86c the [client job](https://github.com/hassanraza-ai/jaba/actions/runs/53111191800/job/164465302514) used the verified component offline. Zed 1.33.0 launched Jaba and received J1001 at the expected range. The [VS Code and VSCodium job](https://github.com/hassanraza-ai/jaba/actions/runs/53111191800/job/164465302345) also passed.

### Beta 2 licensing

- [x] Verified the root Apache 2.0 text inside the local VSIX and Zed packages from 210029e. The VSIX bundle retained eight upstream notices and the Zed inventory covered 90 dependencies. The [editor workflow](https://github.com/hassanraza-ai/jaba/actions/runs/53119486048) passed. Neither package was submitted to an editor marketplace.
