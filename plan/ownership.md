# Ownership and automatic memory management

[Plan](../PLAN.md) · [Compiler](compiler.md)

**Agreed.** The compiler uses ownership analysis to decide when values can be accessed and when cleanup is required. The generated program performs cleanup at runtime. Programmers should not need to free ordinary values manually.

## Agreed inference policy

The compiler infers ordinary ownership transfers and borrows wherever it can determine the intended operation safely. Require explicit keywords only when necessary. If the intent is ambiguous, the [diagnostic](diagnostics.md) should identify the expression and explain what the programmer needs to specify.

## Approved vocabulary

| Concept | Pashto | Roman input |
| --- | --- | --- |
| Owner | `مالک` | `malik` |
| Borrow | `قرض` | `qarz` |
| Move | `انتقال` | `intiqal` |
| Copy | `نقل` | `naqal` |
| Reference | `حواله` | `hawala` |
| Shared | `شريک` | `shareek` |
| Unsafe | `خطرناک` | `khatarnak` |

The preview exposes no raw pointers, explicit reference types, unsafe blocks or shared ownership. These words guide diagnostics and later syntax.

## Example for review

```text
نوم = "حسن"
وليکه(نوم)
وليکه(نوم)
```

The display function reads its input. Each call borrows the text temporarily. The programmer can display the name twice without writing `قرض` or requesting a copy.

## Agreed cleanup rule for locks

Release an acquired lock when its protected scope ends, including an early return. See the [concurrency plan](concurrency.md) for the expected behavior.

## Ownership rules

- A resource has one owner. Moving it transfers responsibility for cleanup.
- Permit multiple shared readers or one exclusive writer at a time. Infer when a borrow ends from its last use where possible.
- Use temporary shared borrows for display operations so printing a name twice is ordinary code.
- Make expensive duplication explicit. Keep ordinary ownership independent of a tracing garbage collector.

## Safety checks

| Example | Required behavior when supported |
| --- | --- |
| Display the same owned text twice | Both reads succeed. |
| Transfer a buffer, then read it from the old owner | Reject the read and point to the transfer. |
| Modify a list while a reader will use it again | Reject the overlapping write. |
| Return a borrow of a local buffer | Reject the escaping borrow. |
| Return early after acquiring a resource | Release each still-owned resource exactly once. |

## v0.1.0 transfer contract

- Integers, Booleans and characters copy. Text and arrays own resources. Initializing or replacing an owning binding from another owner moves it. Reject self-moves. A successful replacement drops the previous value once, after the right-hand side succeeds.
- All aggregate and text function arguments are read-only borrows for the duration of the call. Printing, comparison, counting, iteration and interpolation also borrow. A temporary argument lives through its final use. Reject any move while the value is borrowed, including a move into a later argument's array literal. A loop holds the iterable borrow until it exits.
- A function may return a fresh allocation or move out a local owner. Returning a borrowed parameter, moving a borrowed element into an owner or retaining a borrow beyond its source is rejected. A text index result from an array is a borrow. Array literals take ownership of text elements and copy other scalars. A named text constant materializes an owned value on each use. No implicit deep copy.
- Track each binding as available, moved or potentially moved across all branches and loop back-edges. A read requires availability on every incoming edge. A mutable binding can regain availability via reassignment. Drop only initialized owners in reverse declaration order. Transfer the return value before dropping remaining locals.
- Explicit consuming parameters and shared handles enter a later release with interface annotations. Avoid reference cycles in the preview by limiting arrays to scalars.

### Diagnostic fixture

```text
نوم = "حسن"
بل = نوم
وليکه(نوم)
```

Reject line 3. Show the transfer on line 2 and suggest using `بل`. The sample message is `غلطي — نوم اوس د بل سره دے. په درېمه کرښه کښې بل وکاروه.` A second call to display the same name without the transfer remains valid.

## v0.2 development build

The [name change](../examples/loans.jaba) exercises a shared local loan, independent copy, exclusive edit and consuming call. Local references borrow an existing binding. A reference cannot be stored in an aggregate as a reference, returned as a reference or used to create a longer-lived reference. Copy owned content with `نقل` before returning it. A mutable reference can replace the entire value. In-place changes to individual fields or array elements remain outside this syntax.

J3004 points to an invalid reference declaration. J3005 requires a mutable owner for exclusive access. J3006 links a conflicting operation to the loan that is still needed. The [flow analysis](../crates/check/src/flow.rs) checks reachable uses on each path, including through loops. The backend clears the source of a transfer only for owned types. This also fixes scalar reads after assignment in the original preview.
