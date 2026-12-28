# Language and vocabulary

[Plan](../PLAN.md) · [Specification draft](spec.md) · [Input](input.md) · [Ownership](ownership.md)

**Agreed.** Use Pakistani Pashto words. Aim for code that reads naturally and makes the order of operations clear.

## Blocks · agreed

Indentation groups statements. Indent the body and return to the enclosing indentation level to close it. A fallback branch starts with `ګنې` at the same level as its condition. There is no closing keyword or brace. See the [conditional example and Boolean literals](keywords.md).

## Function calls · agreed

Place the argument list after the function name. Separate arguments with either comma spelling.

```text
نوم = "حسن"
وليکه(نوم)
```

## Operator spellings · agreed

Allow [word-based comparisons](comparisons.md) wherever their symbolic equivalents are valid, including conditions and loops. The same principle applies to [arithmetic and assignment](arithmetic.md). Each Pashto form follows the same type, precedence and evaluation rules as its symbolic equivalent.

## Mutable declarations · agreed

Plain bindings are immutable. Prefix a declaration with `بدلېدونکی` to allow reassignment.

## Vocabulary

Keep [reserved words](keywords.md) separate from [standard library functions](stdlib.md). Use `وليکه` for output and `ولوله` for input.

## Open decisions

- Try inferred static types with whole numbers, text and booleans.
- Use four spaces per level. Decide tab handling and how the editor explains mismatched indentation in right-to-left text.
- Choose spellings with Pakistani Pashto speakers. Record accepted keyboard variants in the input guide separately from the grammar.
