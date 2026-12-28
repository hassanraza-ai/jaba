# Naming types in Pakistani Pashto

[Plan](../PLAN.md) · [Variables](variables.md) · [Boolean values](keywords.md)

**Draft for speaker review.** Aim for words a teacher in Khyber Pakhtunkhwa could use to explain a line of code aloud. The general term for type is `قسم`. Character and array retain their original names. The [absence marker](errors.md) is agreed. Remaining names in the table are proposals. The approved mutable keyword remains `بدلېدونکی`.

| Concept | Name | Example or teaching cue |
| --- | --- | --- |
| Compile-time constant | `ټاکلے` | A fixed value such as seven days in a week |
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

An empty name (`""`) is still text. Use `نشته` when a name is missing entirely. The representation of optional values remains open.

## Review questions

- Does `ليک` or `ليکنه` better describe both a short name and a whole paragraph?
- Does `ټاکلے` make the idea of a fixed value clear when read alongside `بدلېدونکی`?

[Functions](functions.md) use type inference wherever possible. Annotation syntax and decimal representation remain open.
