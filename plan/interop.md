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

## Version 1 native boundary

An adapter accepts a pointer to an array of borrowed values, a count and a writable output slot. It returns a signed 32-bit status. Use C-compatible layout with a signed 64-bit tag and number, a data pointer and a native unsigned size. Integers use tag 1, Booleans 2, UTF-8 text 4, signed 64-bit arrays 5, fixed decimals 8 and bytes 9. Lengths count bytes for text and byte buffers and elements for integer arrays. Decimals count millionths. Text may contain embedded zero bytes. A zero length permits a null pointer. A nonzero length requires aligned, initialized, live storage. Limit each buffer to 16 MiB. Opaque runtime slots are private.

A call returns status zero for success. Codes 1–3 denote bad arguments, incompatible types and invalid UTF-8. A checked failure uses 10, absence uses 11 and runtime faults use their 5000-series code. An adapter may supply a UTF-8 error value. Every output must be returned exactly once to the producer's `jaba_v1_release`, including errors. Never release an input. Consumers copy before release and cannot retain pointers. A library must export that release function even if every output is scalar. It must contain its own exceptions or panics. Calls are synchronous, with no retained callbacks or cross-thread use.

The first examples call a mean function for 12, 15 and 12 and require 13.0. Empty input must yield a checked error. Round-trip پښتو and embedded zeros, reject invalid encodings and exercise repeated calls with independent allocation and cleanup. Loading native code requires trusting its implementation. Only explicitly running a compiled program or loading a shared library may invoke foreign code.

## Python adapter evaluation

The [comparison](../scripts/python-cost.py) builds a small [embedded client](../scripts/python-embed.c) with the matching `python3-config --embed` headers and shared library. It passes the same list to the same Python function as the worker. On this Linux x86-64 host with CPython 3.12.14, median milliseconds over eleven samples were as follows.

| Scores | Fresh embedded process | Reused embedded call | Fresh worker |
| --- | ---: | ---: | ---: |
| 3 | 32.509 | 0.0012 | 36.952 |
| 30000 | 36.627 | 0.358 | 45.165 |

Cold measurements include process creation, imports, conversion, arithmetic and teardown. Warm measurements average 100 calls per sample including C list construction. The worker test sends a prebuilt binary frame via a pipe. These numbers describe the harness. A Jaba application also prepares the request and uses anonymous files to keep timeouts independent of pipe capacity.

Choose an optional one-shot worker for the first Jaba-to-Python implementation. It needs a selected interpreter and installed packages, with no interpreter linkage in a pure executable. The tests observed a checked failure when a worker exited with status 42 and verified recovery after a deadline. In-process embedding would make that exit terminate the host and requires matching development files. Repeated small calls favor a persistent interpreter. Reconsider a reusable worker with a lifetime and cancellation contract when that use case matters. Python callers can import a native Jaba package directly today.
