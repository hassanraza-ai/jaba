# Ownership and automatic memory management

[Plan](../PLAN.md) · [Compiler](compiler.md)

**Agreed.** The compiler uses ownership analysis to decide when values can be accessed and when cleanup is required. The generated program performs cleanup at runtime. Programmers should not need to free ordinary values manually.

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
