# Pashto on a standard keyboard

[Plan](../PLAN.md) · [Language](language.md) · [Toolchain](toolchain.md)

**Agreed goal.** Make Pashto script practical for people who have never used a Pashto keyboard.

## Proposal · Roman input with Pashto completion

Use a small vocabulary of known words and project names. The editor offers Pashto text while the programmer types Latin letters. The saved file contains the characters the programmer accepted. A build needs no keyboard extension.

| What the programmer types | What the editor offers | How to accept |
| --- | --- | --- |
| `ka` in a condition | `که` | Tab |
| `walika` or `wlika` | `وليکه` | Tab |
| `nom` after declaring `نوم` | `نوم` from the current scope | Tab |

Press Escape to keep the original text. Offer a word picker for new names and a deliberate transliteration action for selected text. Never silently convert comments, quoted text, pasted code or filenames. When two names match, show both and require a choice. Undo should restore the original keystrokes.

## Plain editors

Offer the same suggestions through a standalone input tool with a preview and explicit save. A second option is to let the compiler accept a fixed list of Roman keyword aliases directly. That would work in any editor, but would introduce multiple source spellings and possible collisions with variable names. Decide after testing both approaches.

## Review cases

- Write and edit a program without switching keyboards. Reopen it in a plain editor and verify that the text is unchanged.
- Compare `۱۸` and `18` in an expression. Check cursor motion, brackets, comparisons, copy and paste, diagnostics and Git diffs in mixed-direction text.
- Test visually similar characters from common keyboards. Preserve meaningful Pashto letter distinctions. Flag invisible direction controls in code and show their locations.
- Ask speakers to type the same words independently. Use their spellings to choose suggestions and measure how often the first choice is correct.
