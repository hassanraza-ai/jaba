# Jaba · ژبه — design plan

[Public beta v0.12.0-beta.2](plan/public-beta.md) is available for testing. v0.6.0 remains the stable download. The 1.0 release decision stays open.

[**Production roadmap · P1–P12**](plan/production/README.md) · [Current compiler audit](plan/production/01-audit.md)

[**Installation and editor setup · I1–I11**](plan/install/README.md)

[**Quality, maturity and production readiness**](plan/quality/README.md)

[**Active development · v0.7 to v1.0**](plan/to-1.0.md) · [School register](plan/school-application.md)

**Development complete through v0.6.** See the [delivery sequence](plan/roadmap.md), [installed package evidence](plan/v0.6.md) and [compiler evaluation decisions](plan/evaluations.md). The development build adds [language features](plan/v0.2.md), [projects and tools](plan/v0.3.md), [libraries and interoperability](plan/v0.4.md), [concurrency and desktop portability](plan/v0.5.md) and the [ecosystem tools](plan/v0.6.md). [v0.6.0](https://github.com/hassanraza-ai/jaba/releases/tag/v0.6.0) is published.

**v0.1.0 · M0–M6 complete.** The [Ubuntu preview](https://github.com/hassanraza-ai/jaba/releases/tag/v0.1.0) remains available. The [GitHub Pages guide](https://hassanraza-ai.github.io/jaba/) follows the current release. See the [milestone checklist](plan/v0.1.md), [design review](plan/decisions.md), [engineering contract](plan/engineering.md) and [verification matrix](plan/v0.1-tests.md).

Use the versioned reviews for feature availability. The design modules also describe longer-term goals.

| Module | Design question |
| --- | --- |
| [Vision](plan/vision.md) | Which language goals guide tradeoffs? |
| [v0.1.0 roadmap](plan/v0.1.md) | What should the first native compiler release demonstrate and how will it be tested? |
| [Language specification](plan/spec.md) | How do source files, grammar and type rules fit together? |
| [Language](plan/language.md) | What should a short program sound like when read aloud? |
| [Reserved words](plan/keywords.md) | Which words should the compiler reserve, and which should stay available as names? |
| [Comparisons](plan/comparisons.md) | How can programmers write comparisons entirely in Pashto words? |
| [Arithmetic and assignment](plan/arithmetic.md) | Which Pashto words can replace mathematical symbols? |
| [Type names](plan/types.md) | Which everyday Pakistani Pashto words fit the examples? |
| [Custom types](plan/custom-types.md) | How do structures, enumerations and traits work together? |
| [Functions](plan/functions.md) | How do we name functions, return values and start a program? |
| [Variables](plan/variables.md) | How do I declare a variable that can be reassigned? |
| [Keyboard and script](plan/input.md) | How can someone write Pashto code on a Latin keyboard? |
| [Ownership](plan/ownership.md) | When does a value move, and when is it safe to borrow? |
| [Standard library](plan/stdlib.md) | What can learners and application developers build with Jaba's built-in tools? |
| [Optional libraries](plan/extensions.md) | Which specialist capabilities should ship as official packages? |
| [Interoperability](plan/interop.md) | How could Jaba use Python, Rust and C libraries and expose its own functions? |
| [Modules and imports](plan/modules.md) | How does a program use code from another module? |
| [Packages](plan/packages.md) | How do projects declare, resolve and share dependencies? |
| [Developer tools](plan/developer-tools.md) | How can a programmer work with a plain text editor and terminal? |
| [Editor experience and practice](plan/editor-experience.md) | How can people type, navigate, fix and run Jaba in common editors and on the web? |
| [Toolchain](plan/toolchain.md) | How do we build, test and get help in Pakistani Pashto? |
| [Error handling](plan/errors.md) | How do programs handle failures and missing values safely? |
| [Compiler diagnostics](plan/diagnostics.md) | How does a programmer locate, understand and fix an error? |
| [Concurrency](plan/concurrency.md) | How do tasks communicate and release locks safely? |
| [Compiler](plan/compiler.md) | How will the compiler check a program and produce native code? |
| [Documentation](plan/documentation.md) | How will GitHub Pages teach Jaba and provide a complete reference? |
| [Roadmap](plan/roadmap.md) | Which design questions should we answer first? |

**IDE independence.** All essential development workflows must work from a terminal with ordinary UTF-8 files. Editor extensions and the online playground are optional.

**Approved conventions.** The [fourteen core conventions](plan/spec.md) are agreed. The implementation baseline resolves the engineering details for this preview.

**Agreed input model.** Write directly in Pashto or accept suggestions typed in Roman Pashto. Both paths save the same Pashto keywords.

**Agreed syntax.** Indentation defines blocks. Use `ګنې` for the fallback branch. All three [Boolean pairs](plan/keywords.md) denote the same two values.

**Agreed operators.** The six comparisons, six arithmetic operations and assignment each have equivalent Pashto and symbolic forms.

**Agreed keyword.** Use `بدلېدونکی` for mutable variables.

**Agreed function rules.** [Functions](plan/functions.md) support both entry styles, explicit and implicit returns, private visibility by default, type inference, default parameter values and named arguments.

**Agreed vocabulary.** Use `قسم` for type, `انتخاب` for enum and `وګوره` for pattern matching. See [custom types](plan/custom-types.md).

**Agreed error handling.** Use compiler-checked Result and Option types. Give detailed, actionable compiler errors in Pakistani Pashto by default.

**Agreed ownership policy.** Infer ownership and borrowing wherever possible. See [ownership](plan/ownership.md) for the approved vocabulary and an example of two consecutive reads.

**Agreed concurrency model.** Use lightweight tasks, structured concurrency, channels, automatic scheduling across cores, async/await and compile-time data race checks in safe code. Locks release automatically on scope exit, including early returns.

**Approved for exploration.** Evaluate the [compiler architecture](plan/compiler.md), optional libraries and interoperability with Python, Rust and C. The first target is Linux x86-64. Additional targets follow conformance testing.
