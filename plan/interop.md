# Interoperability with Python, Rust and C

[Plan](../PLAN.md) · [Compiler](compiler.md) · [Ownership](ownership.md) · [Packages](packages.md)

**Approved direction.** Explore using existing libraries from Jaba and making Jaba functions callable from other languages. Prioritize Python and Rust. The mechanisms below are the evaluation plan for the interoperability milestone.

## First use cases

| Direction | Proposed bridge | First demonstration |
| --- | --- | --- |
| Jaba ↔ C | A small versioned C calling interface with generated headers and bindings | Pass a UTF-8 buffer and its byte length across the boundary in both directions. |
| Jaba ↔ Rust | Thin wrappers with explicit C-compatible exports and data layouts | Call a Rust statistics function from Jaba and a Jaba scoring function from Rust. |
| Jaba → Python | Optional adapter for a selected Python environment | Pass classroom scores to a Python module and convert a raised exception to a Jaba error. |
| Python → Jaba | A Python package wrapping a compiled Jaba library | Import a Jaba function from Python and call it with Pashto text. |

Keep a pure Jaba executable independent of Python. For Python integration, compare embedding an interpreter with running a separate worker. Measure startup time, data transfer overhead, packaging effort and failure isolation. Include the required Python version and environment in the package guide.

## A single example across languages

A learner has scores 12, 15 and 12. Call a foreign function that returns their arithmetic mean. Expect 13 for all three adapters. Pass an empty collection next. Require a documented failure or absence, with the same meaning in Jaba. A second test round-trips `پښتو` without changing its spelling.

Allow a Pashto alias for an imported function while keeping the original external symbol intact. Show both names in a [diagnostic](diagnostics.md) so a learner can look up the external documentation. No new import keywords are assumed.

## Proposed boundary rules

- Start with fixed-width numbers, length-tagged UTF-8, byte buffers and opaque handles. Define integer ranges, length units and invalid-input behavior.
- Make the lifetime of borrowed data explicit. Default to a copy if a safe wrapper cannot guarantee the requested lifetime and document its cost. Any owned buffer needs a matching release operation from its allocator.
- Wrap raw foreign calls in reviewed adapters. Jaba's compiler cannot prove the internals of foreign code safe. Keep unchecked operations behind the explicit unsafe boundary.
- Translate recoverable failures into [Result](errors.md). Contain foreign exceptions and panics at the boundary. Include the originating library, operation and Jaba call site in error reports.
- Defer callbacks, cross-thread access and asynchronous calls until the design specifies how to retain and release handles, cancel work and enforce thread restrictions.

## Evaluation order

1. Define the common call and data contract on paper. Check the classroom examples and missing-library diagnostics.
2. Test a small C interface and Rust wrapper on one desktop target. Verify cleanup on success and failure.
3. Compare Python adapters using the same examples. Test missing packages and incompatible runtime versions.
4. Repeat on the other desktop targets. Use the results to decide which bindings belong in the toolchain and which ship as optional packages.
