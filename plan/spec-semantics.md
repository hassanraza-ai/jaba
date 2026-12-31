# Expression and program rules

[Specification](spec.md) · [Grammar](spec-grammar.md) · [Ownership](ownership.md)

**Agreed.** Equivalent Pashto and symbolic operators behave alike. Functions allow inference, explicit and implicit returns, named arguments and default parameters. The language supports top-level execution and an explicit entry point. The [fourteen approved conventions](spec.md) also apply here. The following rules complete the preview baseline.

## Precedence from tightest to loosest

| Level | Operators | Grouping |
| --- | --- | --- |
| 1 | Calls and indexing | Left to right |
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
- All preview integers are signed 64-bit. Use checked operations in every build. Accept the magnitude 9223372036854775808 only as the immediate operand of unary minus producing the minimum value. Integer division truncates toward zero. The remainder follows the dividend. Zero divisors and the minimum value divided by −1 (including remainder) fail. Negative exponents fail. Zero to the power zero is one. Exponentiation is checked integer exponentiation by squaring.
- Diagnose invalid literals and invalid required constant expressions at compile time. Other failing operations give a located runtime error only when evaluated, even under optimization. Check every subscript before access. Negative indexes and indexes at or above length fail. Stop ascending ranges at equality before incrementing the maximum integer.
- Use exact type equality. No implicit conversion between text, integers, characters and Booleans. Conditions require a Boolean. Arithmetic, indexes and ordering require integers. Equality supports same-type scalars including exact Unicode text. Decimal tokens, implicit truthiness, array equality and text indexing are unsupported.
- All approved true spellings share one value, as do all false spellings. Infer one element type for an array. An empty array needs a known element type from its context. Array indexing starts at zero.
- Interpolation borrows its operands for display. Print integers with ASCII digits and no grouping. Keep the original contents of text values.

## Bindings and lifetimes

1. Resolve names in the nearest enclosing lexical scope. An initializer is checked before its new name enters scope. The first unmarked assignment to an unresolved local name declares it. When a visible local already exists, a plain assignment updates it and requires mutability.
2. A marked declaration or type annotation explicitly introduces a name. Reject duplicate declarations in one scope. Allow an explicit inner declaration to shadow an outer name. Treat ordinary built-ins as fallback names so a local `شمېر` can hide the counting function.
3. Plain bindings are immutable. `بدلېدونکی` permits reassignment with the same type. `ټاکلے` requires a scalar initializer computed from literals, earlier constants and pure operators. User function calls and interpolation are excluded from constant evaluation.
4. Borrow a read-only argument for the required use. A move transfers ownership and prevents further use through the old binding. Reject overlapping exclusive access and references that outlive their owner. An end of scope releases owned resources on normal and early exits. Moving a value out transfers its cleanup responsibility.
5. Each branch and loop body introduces a scope. Break and continue target the nearest enclosing loop in the current function. A range evaluates its integer bounds once, visits both endpoints in ascending order and is empty if the start exceeds the end. The range header shown here repeats a block without binding a counter.

## Functions and execution

- Resolve function declarations before checking calls. Evaluate supplied arguments in source order, then missing defaults in parameter order at call time. A default can refer to earlier parameters. Reject an unknown or duplicate argument, a positional argument after a named one, or a missing required parameter.
- Check explicit returns and a final expression against a single result type. Reject reachable paths missing a required value. An explicit return outside a function is invalid.
- For executables, run top-level statements in order or invoke one parameterless `شروع()`. Reject both together. Constant declarations and function definitions alone do not count as executable statements. Imports and library roots follow the project milestone.
- A file containing only functions and constants without an entry point can be checked but cannot be built. `شروع()` returns unit. A unit function ends with a bare return, a unit expression or fall-through. The only implicit value return is a direct final expression in the function body. Use explicit returns inside branches. A standalone expression statement discards its value.
- Use monomorphic inference across the file. Function bodies can see functions and earlier file constants, never top-level runtime locals. Recursive groups require explicit parameter and result types. A missing result annotation on a nonrecursive function is inferred. Public visibility is accepted within the single file. See [functions](functions.md) for argument details.

## Preview data and built-ins

Text is immutable UTF-8. Characters hold one Unicode scalar. Arrays are homogeneous one-dimensional sequences of scalars. Require `لړۍ[پوره شمېره]` or another array annotation when the element type cannot be inferred. Indexing yields a scalar. Array element assignment is outside the preview. A foreach loop borrows its array and binds each element read-only.

| Name | Input and result |
| --- | --- |
| `وليکه` | One scalar, displayed once followed by LF. Returns unit. |
| `اوږدوالے` | Array element count or text extended grapheme count using Unicode 16.0, returned as an integer. |
| `شمېر` | An array and a matching scalar, returning the count of equal elements. |
| `مجموعه` | Integer array, returning a checked left-to-right sum starting from zero. |

Print Booleans as `سم` and `ناسم`. Interpolation uses the same scalar rendering without a newline. Local names shadow built-ins. Calling a shadowing non-function gives a diagnostic suggesting a rename. The built-ins take positional arguments. A unit result cannot be bound, passed as a value or printed. Other approved names follow the [library plan](stdlib.md).

## Development amendment · v0.7 L7.1

The following rules extend the preview for builds containing [L7.1](v0.7.md). A one-dimensional array may contain a single named structure or enumeration type, including distinct variants of that same enumeration. Identity follows the declaration. Matching field names alone do not make two types interchangeable. An empty literal still needs a type constraint. An array in a field or variant payload participates in the check for recursive layouts.

A literal or append consumes owned elements. Indexing and iteration provide read access. Use an explicit copy to retain an owned value. Length and reverse work on all supported element types. Existing scalar comparison, sorting, counting, arithmetic, task transfer and foreign ABI restrictions remain in force. Index bounds use the same J5004 diagnostic as scalar arrays.

## Development amendment · v0.7 L7.2 arrays

An element may itself be an array. Limit a contiguous sequence of array constructors to four levels in this implementation. This bounds the type solver's storage per expression. Report J4001 when the limit is exceeded. Each array level has one element type. Rows may have different lengths. Inference propagates inward and outward, so `[[], [1]]` has type `لړۍ[لړۍ[پوره شمېره]]`. A list of empty rows alone requires an annotation or another constraint.

Indexing checks each bound independently. An indexed row is borrowed. Explicitly copying a row before mutation leaves the original matrix unchanged. Append consumes an owned row. Arithmetic and sorting still require suitable scalar elements. Follow nested field dependencies when rejecting cyclic layouts.

## Development extension · v0.7 tuples

Evaluate members from left to right and form an immutable, owned value. Identity follows the number, order and exact types of the members. A tuple of two integers differs from a record with two integer fields. Each distinct shape uses one of the 112 nominal layout slots. Bound the sum of the internal member type lengths plus one byte per member to 8192 bytes. Reject recursive layouts. Task handles, channels, locks, guards and unit cannot be direct tuple members.

Pass an expected tuple shape to its member expressions. An empty array member needs a concrete element type when the tuple is formed. For example, `v: (ليک، لړۍ[ليک]) = ("حسن"، [])` works. Omitting the annotation here gives J2006.

Destructuring consumes its right side once. Match the shape recursively, then bind fresh immutable names in source order. A consumed binding cannot be reused. To retain it, unpack an explicit copy. A zero-based literal index reads a member without consuming the tuple. The normal indexed borrow rules apply, including explicit copy for an owned result. The [tuple example](../examples/tuples.jaba) uses both forms.

## Development extension · v0.7 generic records

An explicit application of a record template selects a concrete immutable layout. Both the template and its ordered argument types participate in identity. Apply any declared trait bounds before constructing an instance. A given combination is shared across annotations, constructors, modules and function specializations. Substitute through array, tuple, outcome and nested record fields. Check each requested layout. Unused template fields may still contain errors. The [class example](../examples/containers.jaba) uses one template for names, marks and named marks.

Nesting a finite type such as `Box[Box[ليک]]` is permitted. Requesting the same template inside its own unresolved field layout gives J4011, even through another template or a growing argument. Limit the combined active application depth of records, sets and dictionaries to 32 and the encoded argument list plus template name to 8192 bytes. Count concrete instances against the shared 112 layout slots. Methods inside generic records and user-defined generic enum declarations remain outside this grammar.

## Development extension · v0.7 ordered collections

Use exactly one scalar type per dictionary key or set member. Compare integers and fixed-point decimals numerically, Booleans with false first, characters by scalar value and text lexicographically by its unchanged UTF-8 bytes. No locale-dependent collation, folding or normalization is applied to text values. Bare `قاموس` and `قاموس[ليک، پوره شمېره]` are the same type. Dictionary values can include arrays, tuples and pupil records. Direct unit, channel and lock values are rejected.

Updates borrow their arguments and return a new collection. Inserting the same key replaces its value. Inserting the same set member twice leaves a single member. Removing an absent key or member preserves all entries. Lookup returns `امکان[V]`. A zero, an empty value and a missing key remain distinct. Set membership returns a Boolean. Union, intersection and difference require two sets of one type. The earlier integer-array overloads remain available.

Materialize an independent, sorted array with `قاموس.کيلۍ` or `ټولګه.ارزښتونه`. A loop reads this snapshot. Reassigning a mutable collection during that loop cannot invalidate the snapshot. An immutable binding still rejects reassignment. There is no in-place iterator mutation. Lookup is logarithmic and a single update currently copies the tree. Measure large classes before adopting the lookup example as the default register implementation.

## Development extension · v0.7 function values

Use an ordered parameter list and one result type for a callable signature. `کار() -> تش` accepts no arguments and returns unit. Calling through a value borrows the callee and its arguments. Supply every argument in order, including those that have defaults at the original named declaration. A function declaring an owning parameter cannot be converted to a borrowing callback. An explicit expected function type can resolve otherwise ambiguous parameters and results. An unresolved signature at the point of conversion gives J2053.

Store, pass and return function values using ordinary ownership rules. A local assignment transfers an owned value. Use `نقل` to retain a second owner. A function parameter borrowed from the caller cannot be returned directly. A callable cannot cross a task boundary. The compiler treats all targets taken as values of the same signature as possible destinations of an indirect call. This can conservatively reject calls under a lock if any such target might block.

A generated dispatcher uses compiler-assigned tags and normal verified calls. A missing tag traps. Function values do not expose native addresses and have no foreign ABI. Direct calls retain the original calling convention. Dynamic dispatch adds one stack frame and currently scans the matching target list.

## Development extension · v0.7 closures

The [closure example](../examples/closures.jaba) uses partial application. Evaluate explicit captures once from left to right. The resulting function takes the original trailing parameters in order and has the same result. Capturing all parameters produces a zero-argument function. The body is a named function, so the same ownership rules apply to its parameters. Implicit captures, anonymous bodies and mutable-reference captures are outside this version.

- `نقل(x)` makes a separate copy at closure creation. `انتقال(x)` follows ordinary move rules, copying scalars and transferring owned values. A closure containing only owned or copied captures may be returned and stored.
- `قرض(x)` creates a shared loan for an existing local. Bind the closure directly to a new immutable name. Call it locally or pass its name directly to a synchronous library algorithm. It cannot be returned, stored in another value, rebound, passed into an arbitrary user function or copied. Capture a copy of the source instead when the function must escape.
- A conflicting write or move before the last invocation gives J3006. Reuse of a transferred owner gives J3001. Direct capture of task, guard, channel and lock values is unsupported. A function value cannot be a task argument.
- The compiler records the target and captured values together. On each dispatch it supplies that environment before the explicit arguments. The native algorithm adapter retains the environment for the synchronous operation and drops retained values on success and failure. It has no global callback state.

## v0.7 development · matching

Evaluate the subject of `وګوره` once. Visit arms in source order. Compare each enclosing tag before inspecting its fields. A tuple pattern must have exactly the declared number of members. Bindings are distinct, immutable and borrowed for the guard and body of that arm. Copy owned data explicitly to keep it. Evaluate a boolean guard once after structural success. A false guard resumes at the next arm. Effects performed by a guard remain visible. The selected body ends the match.

A pattern is unreachable if previous unguarded patterns cover every combination it could accept, or its guard is a literal false. A guarded pattern contributes no coverage, even with a literal true. Each outer case must have complete unguarded coverage of all its nested choices. A binding covers every value at its position. A failed test leaves nested outcomes for later arms. A selected arm must handle an outcome it binds, including before returning early.

The checker partitions uncovered choices at tested field paths. It limits splitting to a shared budget of 65,536 units per match, counting copied paths and tag entries, with a further limit of 4,096 saved regions per split pass. Split large cases into a second match if J4013 appears.

## v0.7 development · expected types

A type annotation on a binding, a parameter default or a function result can determine the specialization of a direct call. Use the function result at an explicit return, including inside a branch, and at a final implicit return. A record constructor requires the same declared template. For a function, match the declared result structure against the expected type. Compare concrete parts exactly, bind parameters in declaration order for specialization, require consistency at every repeated occurrence and require every parameter to be determined. A missing or conflicting substitution gives J2045. Retain explicit brackets for nested calls and ambiguous sites. An explicit specialization always takes precedence.

Reuse the explicit implementation's bound checks, specialization cache and ownership rules. The resulting parameter types flow into the supplied arguments, including named method arguments, tuple members, array elements and option payloads. Copy and transfer preserve this context. See the [class and report example](../examples/context.jaba).

## v0.7 development · Unicode text units

The [text units example](../examples/text-units/README.md) compares UTF-8 bytes, Unicode scalar values and extended grapheme clusters. For each unit, a checked half-open slice permits 0 ≤ start ≤ end ≤ count. Reject a byte offset inside a multi-byte scalar even for an empty range. Validate the original signed 64-bit inputs before any narrowing. Never round an invalid boundary to a nearby valid one. Return the original selected bytes as UTF-8 text without normalization. Scalar and byte selection may separate a combining mark or joiner from the rest of its grapheme. Use graphemes for ordinary reading.

Follow the [source rules](spec-source.md) for identifiers. NFC applies to name comparison. The formatter retains the source spelling of names, strings and comments, including decomposed sequences. Quoted digits from different families remain literal text. J0006 still rejects their mixture in one numeric token.
