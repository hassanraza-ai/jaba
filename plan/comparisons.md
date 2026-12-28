# Comparisons in Pakistani Pashto

[Plan](../PLAN.md) · [Reserved words](keywords.md) · [Keyboard input](input.md)

**Decision.** A programmer can express all six comparisons in Pashto words, including comparisons that use two symbols. Keep symbolic forms available too. Both forms return the same Boolean result and follow the same type rules. Assignment is a separate operation.

## Proposed phrases

The examples ask about a person's age. Read each row as a complete condition. The Pashto wording is open for review.

| Meaning | Symbol | Pashto condition |
| --- | --- | --- |
| Over 18 | `>` | `عمر د 18 نه زيات دے` |
| Under 18 | `<` | `عمر د 18 نه کم دے` |
| At least 18 | `>=` | `عمر 18 يا زيات دے` |
| At most 18 | `<=` | `عمر 18 يا کم دے` |
| Exactly 18 | `==` | `عمر د 18 سره برابر دے` |
| Any age except 18 | `!=` | `عمر د 18 سره برابر نه دے` |

## Combining conditions

These drafts accept ages from 18 through 59 in whole years.

```text
که عمر 18 يا زيات دے او عمر د 60 نه کم دے نو
    وليکه("هو")
```

```text
که عمر >= 18 او عمر < 60 نو
    وليکه("هو")
```

Treat each complete comparison as one operation. In the phrase `18 يا زيات دے`, the word `يا` belongs to the inclusive comparison. Between complete conditions it means logical OR. For example, the following condition accepts ages outside that range.

```text
که عمر د 18 نه کم دے يا عمر 60 يا زيات دے نو
    وليکه("هو")
```

## Review before fixing the grammar

- Test both spellings of every comparison at 17, 18 and 19. At 18, only equality and the two inclusive comparisons should be true.
- Test the combined conditions at 17, 18, 59 and 60. Exactly one condition should match each age.
- Propose reserving common words only within complete comparison phrases where possible. Check how `نه` interacts with negation and range syntax.
- Compare a single-keyword style with these sentence forms. Try a variable or a function call as the threshold. An inclusive comparison must evaluate each operand only once.
- Check mixed-direction display when a Latin keyboard enters digits, and teach both forms together in the [documentation](documentation.md).
