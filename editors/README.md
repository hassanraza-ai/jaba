# Choose your editor

Build the current compiler and runtime together from main. Put their directory on PATH and check `jaba --version`. The v0.6 release provides basic language services. The new local rename, signature help and graphical debugger need this development build. Open only trusted workspaces with these adapters. Review changes and merge the examples with your personal configuration.

| Client | Setup and first check | Removal |
| --- | --- | --- |
| VS Code or VSCodium | Follow the [VSIX walkthrough](vscode/README.md). Check the version and diagnostics. | Disable the extension and remove its settings. |
| Neovim 0.11 | Load [jaba.lua](neovim/jaba.lua) from your init.lua with `dofile('/absolute/path/to/jaba.lua')`. Type walika and press Ctrl-X Ctrl-O. Use gd and leader jf for navigation and formatting. | Remove the dofile line and restart. |
| Helix | Merge [languages.toml](helix/languages.toml) into your user languages.toml. Run `hx --health jaba`. Try Ctrl-X for completion, gd and :format. | Remove both Jaba tables and restart. |
| Emacs 29+ | Load [jaba-mode.el](emacs/jaba-mode.el) with M-x load-file. Open a source file and use M-x eglot, completion-at-point and eglot-format-buffer. | Use eglot-shutdown and remove any startup load line. |
| Sublime Text 4215 | Copy [the syntax](sublime/Jaba.sublime-syntax) to Packages/User. With the LSP package installed, merge the [client entry](sublime/LSP.sublime-settings) into LSP settings. Open a file and check the LSP log. | Remove the syntax and client entry. |
| Vim | Add the absolute [vim directory](vim) to runtimepath, enable filetype plugin on and syntax on. Use :make on a saved file and :copen. | Remove the runtimepath entry. |
| Zed 1.33.0 | Build [the adapter](zed) with Rust and wasm32-wasip2. Use Install Dev Extension on that folder. Check the language server log for Jaba. | Uninstall the development extension. |
| JetBrains | In a trusted project associate *.jaba with text files. Add External Tools with an absolute Jaba executable, arguments `wagora "$FilePath$"` and `wachalawa "$FilePath$"`, working directory `$FileDir$`. Save before invoking. | Remove the two tools and association. |
| Plain editor | Save UTF-8 with four spaces, run `jaba wagora salam.jaba` and then `jaba wachalawa salam.jaba`. Use `jaba walika` for input. | No editor package required. |

For a portable check, save the following two lines. J1001 should point at نام. Replace it with نوم. The result is حسن.

```text
نوم = "حسن"
وليکه(نام)
```

If completion is missing, confirm that the GUI inherits PATH, restart the client and check the file type. A compatible LSP client launches `jaba khidmatgar` over stdio. Use the nearest trusted jaba.toml directory as root. Rust compiler updates require restarting the server. For broken glyphs choose an Arabic-script font and inspect source in logical order before editing punctuation.

## Connect from a development build

The public beta predates these commands. In a new development kit, first check the installation and the list of clients with command-line launchers.

```sh
jaba halat --native
jaba editor
jaba editor neovim
jaba editor neovim --connect
```

The third command previews the exact paths. Use `helix` or `vim` instead of `neovim` for their default profiles. Restart the editor and open a trusted project. To remove an unchanged adapter, use `jaba editor neovim --disconnect`. Never run editor setup with elevated privileges. The CLI checks PATH and standard desktop locations without launching any editor. A desktop entry is a hint, even when the launcher is absent from PATH. The check covers common Windows installation folders, macOS Applications folders and Linux menu entries. Unlisted portable or custom installs can still work. Use `jaba اېډيټر --json` for a path-free report.

If you already have a Helix languages file, a manually installed adapter or a custom profile, use the table above to merge the settings yourself. The CLI refuses to replace personal files. Disconnect before changing an adapter version. For VS Code and VSCodium, use a private VSIX with the setup walkthrough.

## Coverage

[Sublime Text build 4215](https://github.com/hassanraza-ai/jaba/actions/runs/52902197712) passed syntax and live J1001 placement checks on Ubuntu with the LSP package. To verify the same position, use `نوم = "حسن"` on the first line and `x = ["👋"،نام]` on the second. The typo is `نام`. The emoji takes two UTF-16 units. The diagnostic should highlight the name immediately following the comma.

Neovim 0.11.5 has a headless diagnosis, repair and formatting test. Helix 25.07.1 has a real terminal test for diagnostics, formatting and saving. Run `sh tests/clients.sh` after building target/debug/jaba. Zed's [language extension](https://zed.dev/docs/extensions/languages) was tested on Ubuntu 24.04 with Zed 1.33.0, Xvfb and Mesa software rendering. The [host test](../tests/zed.sh) loads the compiled component in a temporary profile, opens a Pashto filename and checks the UTF-16 diagnostic range on the wire. Build the component with `rustup target add wasm32-wasip2` and `cargo build --locked --manifest-path editors/zed/Cargo.toml --target wasm32-wasip2 --release`. An unconverted wasm32-wasip1 module failed to load.

On Ubuntu, install `fonts-noto-color-emoji` if the hand in [the input fixture](../tests/editor-input.jaba) appears as a box. Restart Zed. The Pashto letters joined at 28 px, but the trailing comment appeared on the left and nested brackets followed the right-to-left run. Check the logical order before changing punctuation. Avoid adding directional controls to source code.

JetBrains support uses external tools while a native plugin requires a product-specific [LSP API review](https://plugins.jetbrains.com/docs/intellij/api-notable-list-2025.html). See the [verification record](../plan/editor-experience.md) for untested combinations.

The [Tree-sitter experiment](tree-sitter-jaba) groups bracketed expressions and highlights lexical categories. In a disposable copy of that directory use Tree-sitter CLI 0.25.10 to run `tree-sitter generate --abi 14`, then `tree-sitter parse example.jaba` and `tree-sitter query queries/highlights.scm example.jaba`. The compiler remains responsible for indentation and semantics.

## Diagnose a setup offline

From the repository root run `python3 scripts/editor_doctor.py examples/school/src`. The [diagnostic tool](../scripts/editor_doctor.py) starts the installed compiler in an empty directory, asks the language server for its capabilities and exits. It leaves project code untouched. Add `--compiler /absolute/path/to/jaba` to select a specific executable and `--show-paths` to inspect your local compiler and nearest project root. The default JSON excludes those paths and source content. Review it before sharing. A failed check exits with status 1.

## JetBrains compatibility decision

Use the external-tool recipes above as the common baseline. For future native integration, target the vendor LSP module on IntelliJ IDEA distributions that include it, unified PyCharm from 2025.1, and commercial IDEs such as WebStorm, CLion and RustRover. Android Studio and open-source IntelliJ builds require a different adapter or the terminal. The vendor documents these boundaries in [Supported IDEs](https://plugins.jetbrains.com/docs/intellij/language-server-protocol.html) and [IntelliJ licensing changes](https://plugins.jetbrains.com/docs/intellij/api-notable-list-2025.html). No JetBrains plugin is distributed with this preview.

### Installed editor profiles

Preview with `jaba editor CLIENT`, connect with `jaba editor CLIENT --connect` and remove unchanged files with `jaba editor CLIENT --disconnect`. Do not run these commands from an administrator shell. For a custom installation, `jaba editor --inspect CLIENT ABSOLUTE_PATH` checks an explicit executable without launching it, storing it or printing its path. It cannot infer a version or protocol from a file name.

- For `emacs`, the command installs a mode under the default .emacs.d/jaba folder. In Emacs 29 or newer use **M-x load-file** on the displayed jaba-mode.el, open your file and choose **M-x eglot** in a trusted project. A custom init file stays untouched.
- For `sublime`, restart Sublime Text after the syntax is installed. For diagnostics install the separate LSP package and review the provided LSP.sublime-settings.example before adding its Jaba client to your own settings. Disconnect removes the syntax and example only.
- If you see boxes instead of `ژبه`, choose a font with Pashto letter coverage such as Noto Naskh Arabic and enable a fallback font in your editor. For misplaced cursor positions check bidirectional rendering and UTF-16 position support. A syntax-only client has no completion or debugger. If the editor and terminal disagree, compare the editor's user-level compiler selection to `jaba halat --show-paths`. Never run an unknown binary from a project to identify its version.

### Existing settings in Helix and Sublime Text

The native command refuses an existing settings file. For an optional merge, close the editor, use a trusted checkout or private adapter bundle, and preview locally with Python 3.11+. Replace SETTINGS with the absolute path to your existing languages.toml. For Sublime Text use `sublime` and the path to LSP.sublime-settings. The preview can contain personal settings. Keep it private.

```sh
python3 editors/profile_settings.py helix connect SETTINGS
python3 editors/profile_settings.py helix connect SETTINGS --apply
python3 editors/profile_settings.py helix disconnect SETTINGS
python3 editors/profile_settings.py helix disconnect SETTINGS --apply
```

The helper keeps a private backup beside the file and restores the original bytes on disconnect. Existing Jaba entries, invalid settings, links or manual edits stop automatic changes. Helix comments are retained. Sublime requires strict JSON, without comments or duplicate keys, and its formatting may change until restoration. For other profiles follow the individual client's instructions.

### Private offline Zed component

For development testing, a maintainer can stage a precompiled component with its dependency inventory. From the trusted checkout run

```sh
rustup target add wasm32-wasip2
cargo fetch --locked --manifest-path editors/zed/Cargo.toml
python3 scripts/zed_package.py build dist/zed-kit
python3 scripts/zed_package.py verify dist/zed-kit --sha256 DIGEST
```

Keep the printed digest separately. Replace DIGEST with that value after transferring a private test folder. For the isolated Linux host fixture, set `JABA_ZED_FOLDER` to the absolute verified directory and `JABA_ZED_DIGEST` to the expected hash. The test copies the prebuilt jaba folder into its temporary profile. Closing the fixture removes the profile. Never replace an existing user's extension directory. Public redistribution remains on hold pending license and registry review.
