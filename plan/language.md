# Language and vocabulary

[Plan](../PLAN.md) · [Input](input.md) · [Ownership](ownership.md)

**Agreed.** Use Pakistani Pashto words. Aim for code that reads naturally and makes the order of operations clear.

## Blocks · agreed

Indentation groups statements. Indent the body and return to the enclosing indentation level to close it. A fallback branch starts with `ګنې` at the same level as its condition. There is no closing keyword or brace. See the [conditional example and Boolean literals](keywords.md).

## Two ways to say the same thing

Both drafts display Hassan's name. Read them aloud and compare how they would look inside a larger program.

### A · Function call

```text
نوم = "حسن"
وليکه(نوم)
```

### B · Verb at the end

```text
نوم = "حسن"
نوم وليکه
```

A gives every function the same call shape. B puts the verb where a speaker might expect it. Before choosing B, try two arguments, a nested call and a long expression. Decide whether this order applies to every function or only to statements.

## Operator spellings · agreed

Allow [word-based comparisons](comparisons.md) wherever their symbolic equivalents are valid, including conditions and loops. The same principle applies to [arithmetic and assignment](arithmetic.md). Each Pashto form follows the same type, precedence and evaluation rules as its symbolic equivalent.

## Mutable declarations · agreed

Prefix a declaration with `بدلېدونکی` to allow reassignment.

## Vocabulary

Review [reserved words](keywords.md) separately from library names. For screen output, compare `وليکه` and `وښيه` with speakers. Both are candidates for an ordinary function.

## Open decisions

- Try inferred static types with whole numbers, text and booleans. Review the proposed default for unmarked [variables](variables.md).
- Decide indentation width, tab handling and how the editor explains mismatched indentation in right-to-left text.
- Choose spellings with Pakistani Pashto speakers. Record accepted keyboard variants in the input guide separately from the grammar.
