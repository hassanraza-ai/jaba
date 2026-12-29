# Compiler diagnostics

[Plan](../PLAN.md) · [Compiler](compiler.md) · [Error handling](errors.md) · [Documentation](documentation.md)

**Decision.** Give detailed errors by default in everyday Pakistani Pashto. A learner should be able to locate the problem, understand the cause and make a correction without turning on a special flag.

## Agreed modes

Label errors `غلطي` (ghalti) and warnings `خبردارے` (khabardaray).

| Mode | Output |
| --- | --- |
| Beginner | Step-by-step explanations, examples and learning resources |
| Normal (default) | Detailed cause, source location and suggested correction |
| Expert | Concise technical message with the code and location |
| Machine | Structured JSON for editors and development tools |

The mode changes how findings are presented. All four modes report the same underlying problems.

## Message layout

1. Lead with the problem, a searchable code and the filename, line and column. Use one-based locations in the terminal.
2. Show the relevant source lines. Highlight the exact token or insertion point. Quote it in the message too, so the location is clear without color.
3. Explain what the compiler expected and what it found. Link related locations, such as a declaration or the earlier transfer of ownership.
4. Offer a specific correction when the evidence supports it. Show a corrected line and label uncertain guesses. Leave the source untouched.
5. Link the code to a longer explanation in the GitHub Pages guide. Keep the essential fix available offline.

## Example · a misspelled name

Expected output for a two-line program in which the author declared `نوم` and typed `نام` in the call. The location points to the first character of the argument.

```text
J1001   salam.jaba:2:7
غلطي — «نام» دلته نه پېژندل کېږي.

1 | نوم = "حسن"
2 | وليکه(نام)

په لومړۍ کرښه کښې دې «نوم» ليکلے دے.
ستا مطلب «نوم» دے؟
2 | وليکه(نوم)
```

If several names look similar, show the plausible names in scope and their declarations. Avoid choosing one automatically.

## Reporting several errors

Report independent problems in source order. Group repeated symptoms under the original cause. For example, when an unmatched parenthesis makes later lines hard to parse, point to the opening parenthesis and suppress guesses caused by that one mistake. Summarize errors and warnings separately.

## Review cases

| Case | What a learner should see |
| --- | --- |
| Misaligned `ګنې` | The branch, its matching `که` and the expected indentation |
| Wrong argument type | The argument, expected and actual types, and the parameter declaration |
| Use after move | The failing use, earlier transfer and a suggested borrow when legal |
| Unhandled Result | The call, possible failure and how to handle it or pass it on |
| Missing Option branch | The missing outcome and an example branch under `وګوره` |

Check the same messages in a plain terminal, an editor and a narrow window. Test Pashto letters, combining marks, tabs, digits and Latin file paths together. Keep source offsets distinct from display columns and verify highlights after right-to-left rendering. Ask a new reader to fix the sample using only the diagnostic.

## Preview diagnostic contract

Use stable codes by phase. Reserve J0xxx for source and parsing, J1xxx for names, J2xxx for types, J3xxx for ownership, J4xxx for unsupported features and J5xxx for runtime faults. Retain J1001 for unknown names. Sort independent errors by source position, limit cascades to 20 primary diagnostics per file and show when the list was truncated.

Machine mode writes one UTF-8 JSON object per line to stderr with schema version, code, severity, message, path, zero-based half-open byte range, one-based line and scalar column, related locations and suggested edits. Use null for unavailable locations. Preserve the original source spans after normalization. Never require color or a network connection to understand a fix.
