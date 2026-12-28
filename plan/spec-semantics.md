# Expression and program rules

[Specification](spec.md) · [Grammar](spec-grammar.md) · [Ownership](ownership.md)

**Agreed.** Equivalent Pashto and symbolic operators behave alike. Functions allow inference, explicit and implicit returns, named arguments and default parameters. The language supports top-level execution and an explicit entry point. The [fourteen approved conventions](spec.md) also apply here. Remaining details are proposed.

## Precedence from tightest to loosest

| Level | Operators | Grouping |
| --- | --- | --- |
| 1 | Calls, indexing, field access | Left to right |
| 2 | `**`, `طاقت` | Right to left |
| 3 | Prefix minus `-`, `منفي` | Prefix |
| 4 | `*`, `/`, `%`, `ضرب`, `تقسيم`, `باقي` | Left to right |
| 5 | `+`, `-`, `جمع`, `منفي` | Left to right |
| 6 | All [comparisons](comparisons.md) | One comparison at a time |
| 7 | `نه` | Logical negation of the following comparison |
| 8 | `او` | Short-circuit AND |
| 9 | `يا` | Short-circuit OR |

Explicit parentheses take priority. Evaluate operands once, left to right within a call or binary operation. Skip the right side of AND when the left is false, and of OR when the left is true. Assignment is a statement. In calls and parameter lists the same punctuation introduces a named value or default. Use two comparisons joined by AND for a bounded range.

## Values and conversions

- Infer a static type from the initializer and its required context. An annotation constrains the value. Report both locations when constraints conflict. Ask for an annotation if inference leaves more than one possible type.
- Default unconstrained whole literals to signed 64-bit integers. The draft proposes exact base-ten decimal values for fractional literals. Diagnose out-of-range constants. Decimal precision, rounding, runtime overflow and division behavior still need a numeric specification.
- Require an explicit conversion between already typed integers and decimals. Treat numeric text as text until a checked parser returns a [Result](errors.md). Never convert arbitrary text or numbers to a Boolean in a condition.
- All approved true spellings share one value, as do all false spellings. Infer one element type for an array. An empty array needs a known element type from its context. Array indexing starts at zero.
- Interpolation borrows its operands for display. For the draft examples, print integers with ASCII digits and no grouping. Keep the original contents of text values.

## Bindings and lifetimes

1. Resolve names in the nearest enclosing lexical scope. An initializer is checked before its new name enters scope. The first unmarked assignment to an unresolved local name declares it. When a visible local already exists, a plain assignment updates it and requires mutability.
2. A marked declaration or type annotation explicitly introduces a name. Reject duplicate declarations in one scope. Allow an explicit inner declaration to shadow an outer name. Treat ordinary built-ins as fallback names so a local `شمېر` can hide the counting function.
3. Plain bindings are immutable. `بدلېدونکی` permits reassignment with the same type. The candidate constant marker `ټاکلے` requires a compile-time initializer.
4. Borrow a read-only argument for the required use. A move transfers ownership and prevents further use through the old binding. Reject overlapping exclusive access and references that outlive their owner. An end of scope releases owned resources, including locks, on normal and early exits. Moving a value out transfers its cleanup responsibility.
5. Each branch and loop body introduces a scope. A pattern payload exists only in its arm. Break and continue target the nearest enclosing loop in the current function. A range evaluates its integer bounds once, visits both endpoints in ascending order and is empty if the start exceeds the end. The range header shown here repeats a block without binding a counter.

## Functions and execution

- Resolve function declarations before checking calls. Evaluate supplied arguments in source order, then missing defaults in parameter order at call time. A default can refer to earlier parameters. Reject an unknown or duplicate argument, a positional argument after a named one, or a missing required parameter.
- Check explicit returns and a final expression against a single result type. Reject reachable paths missing a required value. An explicit return outside a function is invalid.
- For executables, run top-level statements in order or invoke one parameterless `شروع()`. Reject both together. Imports, type declarations, constant declarations and function definitions alone do not count as executable statements. Library roots contain declarations and imports only.
- Require each `وګوره` on an enum to handle every variant. A missing branch diagnostic names the omitted variant. This exhaustiveness policy is proposed for review.
