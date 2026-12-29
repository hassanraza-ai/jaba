# Variables and reassignment

[Plan](../PLAN.md) · [Reserved words](keywords.md) · [Assignment](arithmetic.md) · [Ownership](ownership.md)

## Mutable variables · agreed

Use `بدلېدونکی` at the declaration to allow later reassignment. The suggested Roman typing hint is `badledunkay`.

Both examples start at 25 and finish at 26. The second line updates the existing variable, so the keyword appears only once.

### With symbols

```text
بدلېدونکی عمر = 25
عمر = عمر + 1
```

### With Pashto words

```text
بدلېدونکی عمر برابر کړه 25
عمر برابر کړه عمر جمع 1
```

## Default behavior · agreed

Unmarked variables are immutable by default. The compiler must reject the second line below and point to the declaration where the programmer could add `بدلېدونکی`.

```text
عمر = 25
عمر = 26
```

## Constant bindings

Use `ټاکلے` for a [compile-time scalar constant](spec-semantics.md). An ordinary immutable binding may receive a value at runtime. A local type annotation uses `:` followed by a [type name](types.md).
