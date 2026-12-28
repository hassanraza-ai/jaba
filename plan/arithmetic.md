# Arithmetic and assignment

[Plan](../PLAN.md) · [Reserved words](keywords.md) · [Comparisons](comparisons.md)

**Decision.** Programmers can use Pashto words, mathematical symbols or a mixture of both. Each pair represents one operation. Changing the spelling preserves the evaluation order, types, result and errors. Roman hints are for keyboard completion.

## Approved spellings

| Operation | Symbol | Pashto | Roman hint | Example | Expected result |
| --- | --- | --- | --- | --- | --- |
| Addition | `+` | `جمع` | `jama` | `10 جمع 5` | 15 |
| Subtraction | `-` | `منفي` | `manfi` | `20 منفي 8` | 12 |
| Multiplication | `*` | `ضرب` | `zarab` | `4 ضرب 5` | 20 |
| Division | `/` | `تقسيم` | `taqseem` | `100 تقسيم 2` | 50 |
| Remainder | `%` | `باقي` | `baqi` | `17 باقي 5` | 2 |
| Exponentiation | `**` | `طاقت` | `taqat` | `2 طاقت 3` | 8 |
| Assignment | `=` | `برابر کړه` | `barabar kra` | `نتيجه برابر کړه 15` | Stores 15 in `نتيجه` |

## Set a value, then check it

Each of these alternatives stores 15 in the same target. Read each line as a separate example.

```text
نتيجه برابر کړه 10 جمع 5
نتيجه = 10 جمع 5
نتيجه = 10 + 5
```

To check the stored value, write `نتيجه د 15 سره برابر دے` or `نتيجه == 15`. Both comparisons produce true and leave the stored value unchanged.

## Open decisions

- Set precedence and associativity for all spellings together. Test mixed expressions such as `2 جمع 3 * 4` against their symbolic equivalents.
- Specify integer division, division by zero, negative remainders, overflow and unary minus.
- Decide how assignment interacts with declarations and mutability. Decide whether `جمع` can also be a function name outside operator positions.
