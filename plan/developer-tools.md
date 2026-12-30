# Developer tools without IDE dependencies

[Plan](../PLAN.md) · [Editor rollout and browser practice](editor-experience.md) · [Toolchain](toolchain.md) · [Pashto input](input.md) · [Diagnostics](diagnostics.md)

**Agreed.** Jaba must work with any plain text editor that can save UTF-8 and the command-line toolchain. A developer can create, build, run, test, debug and maintain a project without opening an IDE, installing an extension or using a hosted service. All eleven tools below are in scope. The [terminal contract](toolchain.md) defines the preview subset. The remaining tools follow the [roadmap](roadmap.md).

## Tool responsibilities

| Tool | Planned behavior |
| --- | --- |
| Transliteration engine | Offer Roman Pashto completion in a standalone terminal session. Save accepted Pashto text in the source file. |
| Project templates | Create ordinary project files and a manifest from the command line. |
| Formatter | Format files or check them without writing changes. Preserve meaningful indentation and text literals. |
| Linter | Report source locations, explanations and proposed fixes for local use and automated checks. |
| Debugger | Set breakpoints, step through code and inspect Pashto identifiers in a terminal. |
| REPL | Try expressions and inspect results interactively using the same language rules as compiled programs. |
| Documentation generator | Build a browsable API reference locally from source comments and signatures. |
| Migration tools | Preview changes for a language upgrade and apply selected changes from the terminal. |
| Language server (LSP) | Provide completion, navigation and diagnostics to compatible editors as an optional process. |
| VS Code extension | Expose the shared tools through an optional interface. Keep project settings portable. |
| Online playground | Offer a browser sandbox with downloadable UTF-8 source that works locally. |

## Architecture

Share compiler analysis, source positions and diagnostic codes across the CLI, REPL and language server. Let the CLI invoke the compiler directly. Use the same [manifest and lockfile](packages.md) locally and in automated builds. Provide stable exit codes, noninteractive checks and machine-readable diagnostics. An optional Debug Adapter Protocol interface can reuse the terminal debugger's capabilities.

## Full toolchain acceptance walkthrough after the preview

1. Start with the toolchain on a machine without an IDE, graphical display or language server running. Create a project from the terminal.
2. Use a Latin keyboard to enter `walika("Jaba")`. Accept the keyword suggestion and save `وليکه("Jaba")`. Reopen the file in a plain editor. The quoted text must be unchanged.
3. Build and run the saved file with the input tool closed. Expect the output `Jaba`. Introduce a typo and locate it using the terminal diagnostic alone.
4. Correct the typo, run formatting checks, lint and tests, then set a breakpoint and inspect a value. Generate local documentation.
5. Run noninteractive checks on a clean checkout with cached dependencies and no editor configuration. Compare the diagnostic codes with an optional editor session on the same saved source.

Network access may still be needed to fetch uncached dependencies or publish packages. The playground is optional throughout.

## v0.3 terminal tools

The [school project](../examples/school/jaba.toml) includes a [test](../examples/school/tests/score.jaba) and [expected output](../examples/school/tests/score.stdout). The [walkthrough](../docs/development.md) covers checking formatting, fixing lint findings and viewing local generated API documentation. The [tool tests](../tests/tools.py) exercise both scripts, failed tests, read-only formatting, UTF-8 and CRLF preservation, HTML escaping and refusal to overwrite unrelated documentation.

## Language server

The [server](../crates/jaba/src/server.rs) supports full-document synchronization, diagnostics, completion, definitions and formatting over standard I/O. It shares the compiler, Roman vocabulary and formatter with the terminal. Project definitions follow imported names and aliases. Local definitions and completion use token-based scope approximations. Cross-file navigation uses the actual import graph. The [protocol checks](../tests/lsp.py) compare coordinates and codes against the CLI, follow a renamed function and verify unsaved edits leave source unchanged.
