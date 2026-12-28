# Pashto on a standard keyboard

[Plan](../PLAN.md) · [Language](language.md) · [Toolchain](toolchain.md)

**Decision.** Pashto script is the canonical source form. Support direct typing and Roman Pashto input with interactive completion. The compiler recognizes the saved Pashto keywords. Roman hints belong to the input tool and do not reserve names in source. Terminal command aliases are a separate toolchain choice.

## Proposed interaction

Use a small vocabulary of known words and project names. The standalone input tool or an optional editor integration offers Pashto text while the programmer types Latin letters. The saved file contains the characters the programmer accepted. A build needs no keyboard extension.

| What the programmer types | Suggested text | How to accept |
| --- | --- | --- |
| `Kar_oka` at a function declaration | `کار_وکړه` | Tab |
| `gani` at a fallback branch | `ګنې` | Tab |
| `ka` in a condition | `که` | Tab |
| `walika` or `wlika` | `وليکه` | Tab |
| `nom` after declaring `نوم` | `نوم` from the current scope | Tab |

Press Escape to keep the original text. Offer a word picker for new names and a deliberate transliteration action for selected text. Never silently convert comments, quoted text, pasted code or filenames. When two names match, show both and require a choice. Undo should restore the original keystrokes.

## Plain editors

Provide a standalone terminal input tool with suggestions, a preview and explicit save. It must work without an editor plugin or a running language server. A plain editor can always edit the resulting UTF-8 file directly. Whether Latin letters are allowed in user-defined names remains open.

Right-to-left rendering varies across terminals. Preserve logical Unicode source order and provide an optional plain-text view of token names, locations and Roman hints for troubleshooting. See [developer tools](developer-tools.md).

## Review cases

- Write and edit a program without switching keyboards. Reopen it in a plain editor and verify that the text is unchanged.
- Compare `۱۸` and `18` in an expression. Check cursor motion, brackets, comparisons, copy and paste, diagnostics and Git diffs in mixed-direction text.
- Test visually similar characters from common keyboards. Preserve meaningful Pashto letter distinctions. Flag invisible direction controls in code and show their locations.
- Ask speakers to type the same words independently. Use their spellings to choose suggestions and measure how often the first choice is correct.
