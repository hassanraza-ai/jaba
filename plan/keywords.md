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

For an age of 18 the example displays `هو`. For 17 it displays `نه`. The display function name remains provisional.

## Boolean literals · agreed

| True | False |
| --- | --- |
| `رښتيا` | `دروغ` |
| `سم` | `ناسم` |
| `صحيح` | `غلط` |

All six spellings are reserved literals of one Boolean type. Each column denotes a single value. A programmer may mix spellings across pairs. For example, `سم` and `صحيح` compare equal, while `سم` and `غلط` compare unequal.

**Open question.** Which pair should the toolchain display when printing a Boolean result?

## Conditions and logic · agreed

| Pashto | Roman hint | Role |
| --- | --- | --- |
| `که` | `ka` | If |
| `نو` | `no` | Then |
| `او` | `aw` | Logical AND |
| `يا` | `ya` | Logical OR |
| `نه` | `na` | Logical NOT |

Use `او` to require both comparisons and `يا` to accept either. See [word-based comparisons](comparisons.md) for the six comparison operators. The phrases in that table are approved.

## Arithmetic and assignment · agreed

Use `جمع`, `منفي`, `ضرب`, `تقسيم`, `باقي` and `طاقت` for arithmetic. Use `برابر کړه` for assignment. The [operator table](arithmetic.md) gives typing hints and examples. Whether individual words are reserved outside operator positions remains open.

## Loop vocabulary · agreed

| Pashto | Roman hint | Role |
| --- | --- | --- |
| `د هر` | `da har` | For each |
| `کښې` | `ke` | In |
| `تر څو` | `tar so` | While |
| `ودرېږه` | `wadrega` | Break out of the loop |
| `دوام ورکړه` | `dawam warka` | Continue with the next iteration |
| `د` … `نه` … `تر` … `پورې` | `da … na … tar … pore` | From a starting value to an ending value |

The phrase shapes below illustrate the vocabulary. Range endpoint inclusion and the exact loop grammar remain open.

```text
د هر نوم په نومونو کښې
    وليکه(نوم)

د 1 نه تر 10 پورې
    وليکه("سلام")
```

Distinguish the range marker `نه` from logical negation by its position in the phrase.

## Mutable variables · agreed

Use `بدلېدونکی` to declare a [mutable variable](variables.md). The default behavior of unmarked variables is still under discussion.

## Functions · vocabulary

Use `کار_وکړه` (Roman input `Kar_oka`) for function declarations and `واپس ورکړه` for returns. See [functions](functions.md) for the full vocabulary and open syntax choices.

## Keep the list small

- Treat display and input as ordinary functions. The output call above uses a provisional name, `وليکه`.
- Leave project commands and keyboard aliases out of the source grammar.
- Review declaration and ownership syntax in later groups.

## Custom types

Use `Jorka` for the structure keyword in Roman input, `خپل` for self, `خاصيت` for trait and `عملي_کړه` for implementation. Use `قسم` (Qism) for type, `انتخاب` (Intikhab) for enum and `وګوره` (Wagora) for match. See the [traffic light example](custom-types.md).

## Errors and missing values

Use `غلطي` (ghalti) for the error branch of `نتيجه` and for compiler errors. See the [approved vocabulary](errors.md) and [four diagnostic modes](diagnostics.md).

## Ownership and borrowing

See the [seven approved terms](ownership.md) for ownership, borrowing and related operations. Ordinary code relies on compiler inference. Explicit keywords are required only where necessary.

## Concurrency

Use `تالا` (Tala) for lock and `بې_انتظاره` (Be_intizara) for async. See [concurrency](concurrency.md) for the remaining proposals.

## Modules and imports

Use `برخه` for module, `راوړه` for import, `نه` for from and `په_نوم` for as. See [module vocabulary](modules.md) and [package commands](packages.md).
