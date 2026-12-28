# One Pashto toolchain

[Plan](../PLAN.md) · [Input](input.md) · [Language](language.md)

**Agreed.** One tool should provide the development workflow in Pakistani Pashto. Commands, help, diagnostics and suggested fixes should all use familiar wording.

The command line must support the full [development workflow](developer-tools.md) without a graphical session, IDE settings, extension or language server. Project settings live in `jaba.toml`.

## Approved package commands

The [package manager](packages.md) supports Pashto commands and Roman aliases for adding, removing, updating and publishing packages. Each underscore stays inside a single command word.

## Draft command vocabulary

Keep the executable name `jaba` easy to type. Offer a Roman Pashto spelling for each command so a fresh terminal needs no special keyboard. Each pair would invoke the same operation.

| Task | Pashto | Roman keyboard |
| --- | --- | --- |
| Create a project | `jaba نوی salam` | `jaba naway salam` |
| Build | `jaba جوړ کړه` | `jaba jor kra` |
| Run | `jaba وچلوه` | `jaba wachalawa` |
| Test | `jaba وازمويه` | `jaba wazmoya` |
| Help | `jaba مرسته` | `jaba mrasta` |

Treat each word of a multiword command as a separate shell argument. Complete the phrase before interpreting the project path. Keep file paths literal. Terminal aliases can work independently of any decision about Roman keywords in source code.

## Usability checks

Ask a new user to find help, create a project, build it and run it with only a Latin keyboard. Introduce one ownership error. Can the user locate the original transfer, explain the failure and correct it using the Pashto message?

## Open decisions

Review the verbs and Roman spellings with speakers. Choose names for checking, formatting and documentation. Decide how to show both scripts in help while keeping examples easy to copy.
