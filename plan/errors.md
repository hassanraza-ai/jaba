# Error handling and missing values

[Plan](../PLAN.md) · [Custom types](custom-types.md) · [Compiler diagnostics](diagnostics.md)

## Agreed design

Use Rust-inspired Result and Option types with compiler-enforced handling. The names below describe their roles while we choose the Pakistani Pashto spellings.

| Type | Outcomes | Example |
| --- | --- | --- |
| Result | Success with a value or failure with a reason | Reading the school register can fail if the file is inaccessible. |
| Option | A value is present or absent | A successful search may find no pupil with that name. |

An empty register can be a successful read. A missing pupil and a failed read require different responses. The compiler checks how a program handles the possibilities. The actual outcome can depend on runtime data.

## Proposed checks

- Reject a silently discarded Result. Show where it was produced and suggest handling the error or returning the Result to the caller.
- Allow a function to pass a Result or Option on to a caller with a compatible return type.
- Reject using an Option directly as its contained value. Allow the programmer to handle absence explicitly or supply a fallback.
- When using `وګوره` to unpack either type, check every possible outcome. Name any missing branch and show where to add it.

## Walkthrough for review

Open the register. If the read fails, report the reason and stop. Otherwise search for the pupil. Display the pupil's name if found, or explain that no record matched. Test the three outcomes independently.

## Open vocabulary and syntax

Review the names for both types and their variants. Decide how to propagate failures, whether to allow deliberate discards, and how to spell a fallback. Keep `نشته` as a candidate for absence until the [type vocabulary](types.md) is settled.
