# Reserved words · ژبه

[Plan](../PLAN.md) · [Language](language.md) · [Keyboard input](input.md)

A reserved word has a fixed role in the grammar and cannot be used as a variable or function name. Roman hints help type Pashto words. They do not reserve Latin names.

## Fallback branch and blocks · agreed

Use `ګنې` for **else**. Typing `gani` should suggest `ګنې`. Indentation defines each branch. Returning to the enclosing level closes the block, so `بس` is unnecessary and remains available as a name.

```text
که عمر >= 18 نو
    وليکه("هو")
ګنې
    وليکه("نه")
```

For an age of 18 the example displays `هو`. For 17 it displays `نه`. The example uses the proposed words for if, then and display.

## Boolean literals · agreed

| True | False |
| --- | --- |
| `رښتيا` | `دروغ` |
| `سم` | `ناسم` |
| `صحيح` | `غلط` |

All six spellings are reserved literals of one Boolean type. Each column denotes a single value. A programmer may mix spellings across pairs. For example, `سم` and `صحيح` compare equal, while `سم` and `غلط` compare unequal.

**Open question.** Which pair should the toolchain display when printing a Boolean result?

## Conditions and logic · proposed

| Pashto | Roman hint | Role |
| --- | --- | --- |
| `که` | `ka` | If |
| `نو` | `no` | Then |
| `او` | `aw` | Logical AND |
| `يا` | `ya` | Logical OR |
| `نه` | `na` | Logical NOT, with `!` as an alternative under discussion |

Try `ګنې که` for else if as two words. Test `که عمر >= 18 او عمر < 60 نو` and read it aloud before settling the operators.

## Keep the list small

- Treat display and input as ordinary functions. The output call above uses a provisional name, `وليکه`.
- Leave project commands and keyboard aliases out of the source grammar.
- Review loops, functions, returns, declarations and ownership syntax in later groups.
