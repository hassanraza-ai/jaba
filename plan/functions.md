# Functions

[Plan](../PLAN.md) · [Reserved words](keywords.md) · [Keyboard input](input.md)

## Selected vocabulary

| Role | Pashto | Roman typing hint |
| --- | --- | --- |
| Declare a function | `کار_وکړه` | `Kar_oka` |
| Return a value | `واپس ورکړه` | `wapas warka` |
| Entry point | `شروع` | `shuru` |
| Parameter | `ورکړه` | `warkra` |
| Public | `ښکاره` | `khkara` |
| Private | `پټ` | `pat` |

The editor maps the chosen Roman input `Kar_oka` to the Pashto spelling `کار_وکړه`, keeping the underscore. The role names above leave open which words must appear explicitly in a declaration.

## Example for review

```text
کار_وکړه حساب(الف، ب)
    واپس ورکړه الف جمع ب

کار_وکړه شروع()
    وليکه(حساب(5، 10))
```

In this draft, execution begins in `شروع()`. The call to `حساب` returns 15 and the example displays it. A top-level version would omit the second declaration and place the display call at the outer indentation level.

## Open decisions

- Should an executable accept either form? If so, should mixing top-level statements and an explicit entry point produce a compile-time error?
- Should a final expression return its value implicitly?
- When are parameter and return types required? Decide whether `ورکړه` is a term for documentation or part of the declaration grammar.
- Which visibility applies when the programmer omits both visibility words?
