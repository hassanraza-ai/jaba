# IDE-independent Pashto toolchain

[Plan](../PLAN.md) · [Input](input.md) · [Developer tools](developer-tools.md) · [Diagnostics](diagnostics.md)

## v0.1.0 commands

| Operation | Pashto | Roman input |
| --- | --- | --- |
| Help | `jaba مرسته` | `jaba mrasta` |
| Interactive input | `jaba وليکه salam.jaba` | `jaba walika salam.jaba` |
| Check | `jaba وګوره salam.jaba` | `jaba wagora salam.jaba` |
| Build | `jaba جوړ کړه salam.jaba` | `jaba jor kra salam.jaba` |
| Run | `jaba وچلوه salam.jaba` | `jaba wachalawa salam.jaba` |

Print help in both scripts. Match a whole command before interpreting the literal path. Preserve spaces in quoted paths. Show the compiler version with `--version`. For check, build and run, `--diagnostics=normal|beginner|expert|machine` selects [diagnostic detail](diagnostics.md). Default to normal. These flags also support scripts.

The input session works offline. Offer the dictionary, scope suggestions, a Pashto character picker and explicit editing inside quoted text. Preview changes, ask before replacing a file and leave the file untouched on cancellation. A plain editor can bypass the input session. Checking requires no linker.

Building `salam.jaba` in the current directory creates `./salam` by default beside the source. Support `-o PATH`. Protect existing unrelated files and the source from overwriting. Replace a previous Jaba build only on success. Run builds in a private temporary directory and executes only the new artifact. Never execute on check or build. Send diagnostics to stderr and program output to stdout.

| Exit | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Source rejected |
| 2 | Usage, input, installation or system tool failure |
| 3 | Program runtime fault |
| 4 | Internal compiler fault |

## Later project tools

The [project milestone](packages.md) adds `jaba نوی salam` / `jaba naway salam`, `jaba وازمويه` / `jaba wazmoya` and the four approved package operations. Project configuration lives in `jaba.toml`. Formatting, linting, debugging and documentation generation remain independent of an editor.

## v0.3 project commands

Use `jaba نوی salam` or `jaba naway salam` to create a directory with a [manifest and starter file](v0.3.md). Inside it, omit the file from the existing check, build and run commands to select the project. A source path still chooses single-file mode. See the [walkthrough](../docs/index.md).
