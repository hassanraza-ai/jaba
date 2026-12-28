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

The vocabulary is agreed. The grammar for explicit annotations and the operations allowed in unsafe code remain open.

## Example for review

```text
نوم = "حسن"
وليکه(نوم)
وليکه(نوم)
```

If the display function only reads its input, each call can borrow the text temporarily. The programmer can display the name twice without writing `قرض` or requesting a copy. If a function instead takes ownership, a later use must point the learner back to the transfer.

## Agreed cleanup rule for locks

Release an acquired lock when its protected scope ends, including an early return. See the [concurrency plan](concurrency.md) for the expected behavior.

## Proposed rules

- A resource has one owner. Moving it transfers responsibility for cleanup.
- Permit multiple shared readers or one exclusive writer at a time. Infer when a borrow ends from its last use where possible.
- Use temporary shared borrows for display operations so printing a name twice is ordinary code.
- Make expensive duplication explicit. Keep ordinary ownership independent of a tracing garbage collector.

## Cases to settle before syntax

| Example | Expected behavior under the proposal |
| --- | --- |
| Display the same owned text twice | Both reads succeed. |
| Transfer a buffer, then read it from the old owner | Reject the read and point to the transfer. |
| Modify a list while a reader will use it again | Reject the overlapping write. |
| Return a borrow of a local buffer | Reject the escaping borrow. |
| Return early after acquiring a resource | Release each still-owned resource exactly once. |

## Open decisions

Which small values copy by default? How are consuming parameters marked? What lifetime information must appear in public APIs? How should shared ownership and cycles work? Draft the Pashto diagnostic for a moved value before settling the notation.
