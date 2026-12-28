# Reserved words · ژبه

[Plan](../PLAN.md) · [Language](language.md) · [Keyboard input](input.md)

**Status.** No individual words have been approved yet. Each table is a proposal. When a group is approved, record the accepted spelling and meaning here. Keep typing hints editable independently.

A reserved word has a fixed role in the grammar and cannot be used as a variable or function name. Only the Pashto spelling would be reserved. The Roman column shows what someone could type to bring up a suggestion.

## 1. Conditions · proposed

| Pashto | Roman hint | Role |
| --- | --- | --- |
| `که` | `ka` | Start a condition (if) |
| `نو` | `no` | Start the matching branch (then) |
| `ګنې` | `gane` | Start the fallback branch (else) |
| `بس` | `bas` | Close a block (end) |

```text
که عمر >= 18 نو
    وليکه("هو")
ګنې
    وليکه("نه")
بس
```

Read the example aloud. Compare `ګنې` with `کنه` for the fallback. Try removing `بس` and using indentation alone, especially with nested conditions. If indentation closes blocks, leave `بس` available as a name. For another condition, try `ګنې که` as two existing words.

## 2. Logic and values · proposed

| Pashto | Roman hint | Role |
| --- | --- | --- |
| `او` | `aw` | Logical AND |
| `يا` | `ya` | Logical OR |
| `رښتيا` | `rishtya` | True |
| `دروغ` | `darogh` | False |

Try `که عمر >= 18 او عمر < 60 نو`. Review whether a pair meaning correct and incorrect would sound more natural for boolean values. Decide negation separately after trying it in a sentence.

## Keep the list small

- Treat display and input as ordinary functions. For example, the output call above uses a provisional function name, `وليکه`.
- Leave project commands and keyboard aliases out of the source grammar.
- Review loops, functions, returns, declarations and ownership syntax in later groups. Try complete examples before reserving common words.
