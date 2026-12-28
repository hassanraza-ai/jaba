# Planning roadmap

[Plan](../PLAN.md) · [Vision](vision.md)

Review the [core specification](spec.md) alongside the [reserved words](keywords.md) and keyboard walkthrough. These milestones produce design decisions and examples. The [v0.1.0 roadmap](v0.1.md) proposes the implementation sequence and [release checks](v0.1-tests.md). Implementation is a later phase.

| Order | Discussion | Ready to move on when… |
| --- | --- | --- |
| 1 | [Script and input](input.md) | A keyboard walkthrough covers a new identifier, ambiguous spelling, a string and a plain-editor fallback. |
| 2 | [Language](language.md) | Speakers have reviewed a greeting, a condition and a two-argument function. Each has one agreed reading and expected output. |
| 3 | [Ownership](ownership.md) | Examples distinguish moves, copies and borrows. Each invalid example has a proposed Pashto explanation. |
| 4 | [Toolchain](toolchain.md) | The [IDE-independent walkthrough](developer-tools.md) covers both Pashto and Latin keyboards, terminal debugging and automated checks. |
| 5 | [Compiler](compiler.md) | We have chosen an initial platform, backend evaluation criteria and the smallest program that will exercise ownership and native output. |
| 6 | [Documentation](documentation.md) | A learner can follow a draft lesson and find the corresponding reference entry in the proposed GitHub Pages navigation. |
| 7 | [Interoperability](interop.md) | We can trace one call in each direction, including data ownership, runtime requirements and failure handling. |
| 8 | [Optional libraries](extensions.md) | Each candidate has an example, package boundary and evaluation criteria. |

## First walkthrough

A learner enters their name, displays it twice and then edits it. Trace the exact keys, saved source, expected output and build command. This tests keyboard access, repeated reads and command vocabulary in one example. Then change the example to transfer an owned buffer and try to read it again. Draft the error the learner should see.
