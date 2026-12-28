# Language and vocabulary

[Plan](../PLAN.md) · [Input](input.md) · [Ownership](ownership.md)

**Agreed.** Use Pakistani Pashto words. Aim for code that reads naturally and makes the order of operations clear.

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

## Candidate vocabulary

| Meaning | Draft | Question for speakers |
| --- | --- | --- |
| Display text | وليکه / وښيه | Which best distinguishes screen output from writing a file? |
| If … then | که … نو | Does the condition read naturally with a comparison? |
| Otherwise | ګنې | Which spelling is most familiar? |
| End a block | بس | Would indentation alone be clearer? |

## Open decisions

- Try inferred static types with whole numbers, text and booleans. Decide how reassignment works and how a programmer requests a mutable value.
- Compare indentation and explicit block endings using nested conditions.
- Choose spellings with Pakistani Pashto speakers. Record accepted keyboard variants in the input guide separately from the grammar.
