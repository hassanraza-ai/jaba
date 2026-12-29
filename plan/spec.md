# Jaba · ژبه — core language specification v0.1.0

[Plan](../PLAN.md) · [Vocabulary](keywords.md) · [Compiler](compiler.md)

**Frozen planning baseline.** The fourteen conventions below were explicitly approved. The remaining engineering decisions apply to this preview under the delegated planning mandate. [Release scope](v0.1.md) limits the examples on broader feature pages. Changes require a recorded decision, specification update and revised tests.

| Section | Topics |
| --- | --- |
| [Source and projects](spec-source.md) | File layout, UTF-8, RTL input, names, digits, layout tokens, comments and interpolation |
| [Grammar](spec-grammar.md) | Token-level EBNF for a core program, declarations, blocks and expressions |
| [Meaning](spec-semantics.md) | Precedence, inference, conversions, scope, evaluation and ownership |
| [Review cases](spec-cases.md) | Expected output, rejection cases and checks for ambiguous Pashto phrases |

## Read a program from source to result

```text
## Add a bonus to a score.
کار_وکړه حساب(نمرې، اضافه = 2)
    نمرې جمع اضافه

نوم = "حسن"
ټول = حساب(۱۶)
که ټول 18 يا زيات دے نو
    وليکه("{نوم} — {ټول}")
ګنې
    وليکه("بیا کوشش وکړه")
```

1. The input tool saves Pashto source. The compiler reads the digits in `۱۶` as sixteen.
2. The call uses the default bonus of two. The final expression returns eighteen.
3. The entire phrase `18 يا زيات دے` is the inclusive comparison. The equality case takes the first branch.
4. With interpolation and the ASCII output format, the program prints `حسن — 18`.

## Approved conventions

| # | Area | Rule |
| --- | --- | --- |
| 1 | Files | Use the `.jaba` extension. |
| 2 | Indentation | Indent four spaces per block level. |
| 3 | Comments | Start a line comment with `#`. |
| 4 | Documentation | Introduce documentation comments with `##`. |
| 5 | Interpolation | Insert a name inside a string with `"{نوم}"`. |
| 6 | Identifiers | Allow Pashto and Latin identifiers. Pashto remains the keyword language. |
| 7 | Numerals | Accept `123`, `۱۲۳` and `١٢٣` as the same number. |
| 8 | Separators | Accept both `،` and `,` as commas. |
| 9 | Arrays | Index from zero. |
| 10 | Variables | Plain bindings are immutable. Use `بدلېدونکی` for reassignment. |
| 11 | Ranges | Include both endpoints. The range from 1 to 10 visits ten values. |
| 12 | Integers | Default to signed 64-bit integers. |
| 13 | Function calls | Use parentheses after the function name, as in `وليکه(نوم)`. |
| 14 | Statements | A semicolon is unnecessary. |

## Scope and precedence

The scanner, core EBNF, semantics and [ownership rules](ownership.md) define the single-file preview. For an unsupported feature, issue a located diagnostic before generation. The [design review](decisions.md) records the boundary with the longer-term language. Earlier drafts are preserved in Git history.
