# Jaba · ژبه — core language specification draft

[Plan](../PLAN.md) · [Vocabulary](keywords.md) · [Compiler](compiler.md)

**Planning status.** The project has agreed to formalize the language. The linked feature plans record approved choices. New rules here are proposals for review. Examples describe expected behavior before implementation.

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
4. Under the proposed interpolation and number formatting rules, the program prints `حسن — 18`.

## Decisions for the first review

| Question | Draft choice | Consequence |
| --- | --- | --- |
| How do calls read? | `وليکه(نوم)` | One call form works for nested calls and named arguments. Verb-final calls remain a separate option. |
| How are blocks indented? | Four spaces per level | The compiler can name the exact expected indentation. |
| May a plain binding change? | Require `بدلېدونکی` for reassignment | A second assignment to a plain binding is a compile-time error. |
| Can a file mix top-level execution and `شروع()`? | Reject the combination | Every executable has one unambiguous starting point. |
| Does a range include its end? | Include both integer endpoints | The range from 1 to 10 visits ten values. |

## Scope of this draft

This is the first grammar slice. It covers the worked program and the cases linked above. Detailed grammar for traits, generics, explicit ownership annotations, error propagation, task creation, foreign declarations and selective imports remains open. Their approved design goals continue to apply. No compiler, runtime or editor changes are included.
