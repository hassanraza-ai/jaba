# Compiler and target evaluations

[Roadmap](roadmap.md) · [Compiler policy](compiler.md) · [Ecosystem review](v0.6.md)

**In progress.** Run these experiments separately from the production compiler. Keep new dependencies out of a normal workspace build. An evaluation can recommend deferral. A backend with incomplete semantics cannot replace the current path.

- [ ] **In progress · F1** — Compare C17, direct LLVM and Cranelift on the same checked arithmetic functions. Verify results and overflow in a common calling convention. Include a rejection for unsupported operations. Measure generation, object size and native execution separately. Compare a real CLI build with the probes and identify unfair comparisons.
- [ ] **F2** — Rebuild after editing one function, changing its dependencies and inserting a previously unseen error. Check incremental work against clean compilation. Identify the inputs needed to avoid stale outputs.
- [ ] **F3** — Evaluate browser, Android and bare-metal targets after independent desktop testing. Confirm actual execution, the scope of runtime dependencies and the remaining host-specific requirements. Avoid claiming device support from object generation alone.
- [ ] **F4** — Assess compiler dependencies and language expressiveness for self-hosting. Exercise a compiler component in Jaba. Identify blockers to a complete bootstrap and state the adoption decision.

Use the native conformance runs as the baseline. Record the specimen, host, tools, limits, commands and measurements for reproducibility. No experimental backend, public release or site deployment is enabled by this review.
