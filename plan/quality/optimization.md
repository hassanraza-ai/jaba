# Q2 · Native compiler optimization

[Runtime measurements](runtime.md) · [Coordination](../to-1.0.md) · [Independent review](../reliability-review.md)

Base 3775fc0. Improve the generated C for ordinary Jaba programs. Preserve the public language, ownership checks, ABI, cancellation points, debugger, diagnostics and checked arithmetic. Preserve a baseline mode for comparisons.

- [ ] In progress. Profile release arithmetic, collection, parse, task and school requests with validated answers. Identify avoidable work and measure the cost of building the program.
- [ ] Implement a bounded optimization. Keep cleanup on returns, faults and cancellation. Compare generated code and end-to-end behavior against the baseline including overflow and nested calls.
- [ ] Measure repeated paired runs, memory, instruction counts and build cost. Drop any unsafe change. Report regressions, raw data and host limits separately.
- [ ] Run workspace, sanitizer, native, browser and desktop checks on the integrated changes.
- [ ] Independent review remains separate. Trace generated cleanup and worker and foreign boundaries on the pinned revision. Record review findings in a separate file and coordinate fixes through the board. Do not treat these measurements as approval.

This cycle leaves publication on hold and participant testing pending.
