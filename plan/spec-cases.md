# Core review cases

[Specification](spec.md) · [Grammar](spec-grammar.md) · [Rules](spec-semantics.md)

These are required outcomes for a future implementation. A syntax check alone cannot verify output, types, ownership or error messages.

## Expressions

Assume `عمر` is an integer with value 18. Evaluate the following expressions independently.

| Expression | Expected | Reason |
| --- | --- | --- |
| `2 جمع 3 * 4` | 14 | Multiplication binds first. |
| `(2 جمع 3) ضرب 4` | 20 | Parentheses change grouping. |
| `2 ** 3 طاقت 2` | 512 | The exponent is 3 squared. |
| `-2 ** 2` | −4 | Negate the power. |
| `عمر 18 يا زيات دے` | True | Includes equality. |
| `عمر د 18 نه زيات دے` | False | Strict comparison. |
| `عمر د 18 سره برابر نه دے` | False | The values are equal. |
| `عمر د 18 نه کم دے يا عمر 60 يا زيات دے` | False | The first OR combines conditions. The second belongs to the threshold. |
| `نه عمر == 17 او سم` | True | Compare before negating. |
| `۱۸ == 18` | True | Separate literals can use different digit sets. |

## Programs

- The [worked example](spec.md) should print `حسن — 18` once. Change the argument to `۱۵` to take the fallback branch.
- Run both [function examples](functions.md) separately. The first displays 15. The other displays 15 and then 7.
- Display `"{{نوم}}"` to check that literal braces survive. The expected text is `{نوم}`.
- Enter the same source through a plain UTF-8 editor and the Roman input tool. Compare stored tokens, output and diagnostic ranges. Repeat with CRLF and no final newline.
- In the [range example](keywords.md), expect ten lines. With equal bounds expect one line. With descending bounds expect none.

## Rejections by phase

| Phase | Input or change | Expected diagnostic |
| --- | --- | --- |
| Scanner | A tab before a block statement | Highlight the tab and show the expected four spaces. |
| Scanner | A numeral `1۸` | Identify mixed digit families in one literal. |
| Scanner | A hidden directional override inside a name | Identify its code point and location. |
| Parser | `که عمر >= 18` followed by a body | Point after the condition and suggest `نو`. |
| Parser | `1 < عمر < 60` | Highlight the second comparison and suggest two conditions joined by `او`. |
| Names | Interpolate an unknown name | Highlight just that name inside the string. |
| Types | Add numeric text to an integer | Report both types and explain that parsing text as a number requires a later library feature. |
| Binding | Assign twice to an unmarked local | Link the second assignment to its declaration. |
| Ownership | Use the old owner after a move | Show both the move and the invalid use. |
| Entry point | Add a top-level call alongside `شروع()` | Point to both starting locations. |
