# Error handling and missing values

[Plan](../PLAN.md) · [Custom types](custom-types.md) · [Compiler diagnostics](diagnostics.md)

## Agreed design

Use Rust-inspired Result and Option types with compiler-enforced handling. The English type labels below map to the agreed Pakistani Pashto vocabulary.

| Type | Outcomes | Example |
| --- | --- | --- |
| Result | Success with a value or failure with a reason | Reading the school register can fail if the file is inaccessible. |
| Option | A value is present or absent | A successful search may find no pupil with that name. |

An empty register can be a successful read. A missing pupil and a failed read require different responses. The compiler checks how a program handles the possibilities. The actual outcome can depend on runtime data.

## Required checks when Result and Option ship

- Reject a silently discarded Result. Show where it was produced and suggest handling the error or returning the Result to the caller.
- Allow a function to pass a Result or Option on to a caller with a compatible return type.
- Reject using an Option directly as its contained value. Allow the programmer to handle absence explicitly or supply a fallback.
- When using `وګوره` to unpack either type, check every possible outcome. Name any missing branch and show where to add it.

## Walkthrough for review

Open the register. If the read fails, report the reason and stop. Otherwise search for the pupil. Display the pupil's name if found, or explain that no record matched. Test the three outcomes independently.

## Agreed vocabulary

| Role | Pashto | Roman input |
| --- | --- | --- |
| Result | `نتيجه` | `natija` |
| Success / Ok | `کامياب` | `kamyab` |
| Error / Err | `غلطي` | `ghalti` |
| Option | `امکان` | `imkan` |
| Some | `شته` | `shta` |
| None | `نشته` | `nishta` |
| Try | `کوشش_وکړه` | `koshish_oka` |
| Fail | `ناکام` | `nakam` |
| Panic | `بند_کړه` | `band_ka` |
| Warning | `خبردارے` | `khabardaray` |

## Development build · file input

```text
ځواب = فايل_ولوله("data.txt")
وګوره ځواب
    کامياب(معلومات)
        وليکه(معلومات)
    غلطي(مسئله)
        وليکه(مسئله)
```

The second branch displays the reason the read failed. The [register program](../examples/register.jaba) combines a read with a lookup. The display function is `وليکه`.

## Release boundary

In v0.1.0 the four built-ins provide no user-visible fallible return. A runtime fault is reported with its original location and a failing exit status. The v0.2 development build implements the [outcome contract](v0.2.md). Require exhaustive `وګوره` or return the value to a compatible caller. Reject silent discard. Express fallbacks with an explicit absence branch. Add propagation shorthand only after the full form works.
