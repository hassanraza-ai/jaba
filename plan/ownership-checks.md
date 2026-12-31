# Ownership checks for v0.8

[Milestone](v0.8.md) · [Source vocabulary](ownership.md) · [Rules for calls and captures](spec-semantics.md)

The compiler must explain source mistakes with their original error codes. [Move, result and loan checks](../crates/check/src/flow.rs) run before the [final IR check](../crates/ir/src/verify.rs). The native backend [checks again](../crates/codegen/src/lib.rs) before writing C. J9003 or J9004 on a well-formed source program indicates a compiler defect. Save the smallest reproducer and toolchain revision.

## Required invariants

1. A value has a single declared concrete type and belongs to a frame. A frame lists a register at most once. A label has one instruction position. An argument number, branch destination or debug local must resolve in its own frame.
2. A required parameter is available at entry. An optional parameter becomes available on the supplied edge or when its default finishes successfully. A call must account for each declared slot. Omitting a required input is invalid. The inputs match the ordered parameter types. A regular call takes the result type. Spawning an integer-returning job produces a task handle.
3. Read operands before replacing a destination. A value must be initialized on **every** path reaching its use. Intersect the available slots at each label, revisit after a loop removes any available value, and stop at returns and traps. Unreachable instructions still undergo structural checks.
4. A transfer clears an owned source. A scalar read leaves the original available. A fresh assignment can restore a moved slot. A return moves its result out of the frame. The private REPL snapshot can observe an empty slot as a deletion, with a live output path. Ordinary expressions cannot read such a slot.
5. A loan marker can track access to an initialized owner. It cannot be passed or returned as a runtime value. Shared readers can coexist. A conflicting move or mutation before a later use is invalid. Exclusive access prevents other reads and writes until the last use. Taking another trip through a loop can extend the lifetime.
6. An indexed owned value remains borrowed. Copy it explicitly before returning it. An environment captured by borrow cannot escape in a return, collection or task. Synchronous calls through it extend the loan through the final call. An environment captured by copy or transfer can escape if its type and ownership allow it.
7. A local result must be read on every path before replacement or exit. A failed guard leaves the original subject available. A selected branch must handle any result it binds. An early failure must release initialized temporaries on the same path as a successful return.
8. Cleanup may visit an empty register, including after a failed partial pattern test. Dropping an empty slot has no effect. Replacement releases the old owner. Normal, early, cancelled and faulting native exits must drain the remaining frame slots in reverse order. Check this last obligation with runtime tools under R8.2.

## Reproduce

- Run `cargo test -p jaba-ir --locked --offline` to exercise [malformed and valid instruction sequences](../crates/ir/tests/initialization.rs). These cover missing initialization at joins, loops, transferred values, defaults, duplicate labels and slots, alias markers and noncontiguous global register numbers.
- [Eight source pairs](../tests/ownership.json) each make one meaningful change to a working program. [Native tests](../tests/native.py) check the rejection code before building and running accepted variants in both modes. Use `--memory` on Linux for Valgrind. [Practice tests](../tests/practice.mjs) share the accepted programs and rejection codes.
- The checker verifies reachability and register state. Opaque runtime operations, foreign pointer lifetimes, cancellation and allocator behavior require separate boundary tests. The compiler does not promise formal verification of those components.
