# Architecture review · v0.1.0

[Plan](../PLAN.md) · [Specification](spec.md) · [Engineering](engineering.md) · [Release checks](v0.1-tests.md)

**Review boundary.** Reviewed 35 linked planning documents at revision `2acc125`. The initial release is a terminal-driven, single-file language preview. The following decisions close gaps identified in the review. The reviewed scope includes the full plan index and its linked subpages. The review concerns design consistency only. Runtime and performance evidence must come from development.

| Finding | Decision and reason | Where to verify |
| --- | --- | --- |
| Multiple implementation paths competed for the first release. | Start with Rust, typed IR, C17 emission and Clang on Linux x86-64. One code path keeps native testing tractable and introduces an explicit system build dependency. | [Compiler](compiler.md), [engineering](engineering.md) |
| The EBNF accepted later features while the preview deferred them. | Give the first release its own closed grammar. Later forms remain documented with their owning milestone. | [Grammar](spec-grammar.md), [roadmap](roadmap.md) |
| Input suggestions could be mistaken for aliases in source. | Save accepted Pashto spellings. Recognize Roman aliases at the terminal and in the input tool. Match names in logical Unicode order. | [Input](input.md), [source](spec-source.md) |
| A single word can be an operator, an identifier or part of a phrase. | Reserve a small set, match complete phrases in context and give operators precedence over threshold names. Keep built-ins shadowable. | [Keywords](keywords.md), [comparisons](comparisons.md), [arithmetic](arithmetic.md) |
| Numeric overflow and scope exits could vary between builds. | Fix checked i64 behavior and cleanup in typed IR. Test optimized and debug binaries with the same fixtures. | [Semantics](spec-semantics.md), [ownership](ownership.md) |
| Two entry styles and implicit returns needed boundaries. | Exactly one start per executable. Defaults run at call time. Recursive interfaces require types. | [Functions](functions.md), [review cases](spec-cases.md) |
| Full library and IDE plans exceeded the first compiler milestone. | Four built-ins, terminal input and command-line diagnostics ship first. Project and editing features are sequenced separately. | [Library](stdlib.md), [toolchain](toolchain.md), [developer tools](developer-tools.md) |
| The safety model needed a clear limit. | No external handles, concurrency, unsafe syntax or public ABI in the first preview. Require independent tests before expanding those boundaries. | [Interoperability](interop.md), [concurrency](concurrency.md), [errors](errors.md) |
| There was no controlled path from design to a published artifact. | Gate development on owner approval, release on evidence, and external publication on separate authorization. | [Milestones](v0.1.md), [documentation](documentation.md) |

## Risks to track during implementation

| Risk | Earliest check | Response |
| --- | --- | --- |
| Incorrect RTL highlighting in a plain terminal | M1, mixed names, combining marks and digits | Quote the offending token and location and supply a logical-order fallback. |
| Ambiguous phrase parsing | M2, symbolic and Pashto expression pairs | Compare normalized trees and add a regression before changing a rule. |
| Double cleanup on partial moves | M3–M4, branch and loop fixtures | Reject uncertain reads and inspect drop flags at every exit. |
| Native toolchain portability or overhead | M0 smoke build and M4 timings | Record dependencies and isolate the backend so a later replacement preserves semantics. |
| Growth in compile time or memory | M4–M6, fixed source sizes and nested expressions | Measure peak memory, elapsed time and output size on the same host. Investigate superlinear scaling before widening limits. |

**Approval requested.** Begin M0 and proceed through the six later development milestones as their gates pass. Stop for material changes to scope, public compatibility or external publication. Nothing here records approval to execute those steps.
