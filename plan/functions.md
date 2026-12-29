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

The editor maps the chosen Roman input `Kar_oka` to the Pashto spelling `کار_وکړه`, keeping the underscore. Use `ورکړه` as the parameter label in documentation. Parameters in source need no introducer.

## Five agreed rules

1. **Entry point.** A program may start with top-level statements or define an explicit `شروع()` function.
2. **Returns.** Use `واپس ورکړه` for an explicit return, including early exits. A final expression can also provide the result implicitly.
3. **Visibility.** Functions are private by default. Mark a public function with `ښکاره`. The explicit private spelling is `پټ`.
4. **Types.** The compiler infers parameter and return types wherever possible.
5. **Parameters.** A parameter can have a default value. Callers may supply arguments by name.

## Two ways to write a program

Both programs follow the preview grammar.

### Explicit return and entry point

```text
کار_وکړه حساب(الف، ب)
    واپس ورکړه الف جمع ب

کار_وکړه شروع()
    وليکه(حساب(5، 10))
```

Execution starts in `شروع()`. The private function `حساب` returns 15 and the program displays it.

### Top-level calls and implicit return

```text
کار_وکړه حساب(الف، ب = 10)
    الف جمع ب

وليکه(حساب(5))
وليکه(حساب(الف = 5، ب = 2))
```

The first call uses the default of 10 and displays 15. The second supplies both arguments by name and displays 7. The final expression in the function gives the result in both calls.

## Call contract

Define each name once per parameter list. Required parameters precede optional ones. A default is evaluated at call time only if omitted. Named arguments use either assignment spelling and follow positional arguments. A mixed entry point is a compile error with both source locations highlighted. Require fully annotated recursive signatures. For other functions infer types from body constraints, defaults and calls, requiring annotations where they do not determine a unique type. See [execution rules](spec-semantics.md).
