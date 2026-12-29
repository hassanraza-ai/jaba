# Naming types in Pakistani Pashto

[Plan](../PLAN.md) · [Variables](variables.md) · [Boolean values](keywords.md)

**Selected names.** The table includes both the first preview and the next library milestones. `قسم` is the general type term. Decimals and absence are implemented in the [v0.2 development build](v0.2.md).

| Concept | Name | Example or teaching cue |
| --- | --- | --- |
| Compile-time constant | `ټاکلے` | A fixed value such as seven days in a week |
| Unit return | `تش` | A function with no returned value |
| Type | `قسم` | What kind of value is this? |
| Integer | `پوره شمېره` | A whole number such as −3, 0 or 25 |
| Decimal | `اعشاري شمېره` | A number such as 2.5 |
| String | `ليک` | A name, a sentence or any text |
| Character | `حرف` | One character such as `پ` |
| Boolean | `هو_نه` | A question with a yes or no answer |
| Array | `لړۍ` | An ordered row of names |
| Absent value | `نشته` | No value was supplied |

## Try reading a school register

```text
نوم: ليک = "حسن"
عمر: پوره شمېره = 12
حاضر: هو_نه = سم
```

Here `هو_نه` names the type. The value `سم` is one of the six approved Boolean spellings. The underscore keeps the name together and avoids interpreting `نه` as negation.

An empty name (`""`) is still text. Use `نشته` when a name is missing entirely. Optional values arrive with [Result and Option](errors.md).

## Preview annotations

Use `:` for a binding or parameter and `->` for the result. Use `لړۍ[حرف]` for an array of characters. `ټاکلے` introduces a compile-time constant. See [the grammar](spec-grammar.md). The later decimal type uses explicit precision and rounding at conversion boundaries. The first release diagnoses decimal literals as unsupported.
