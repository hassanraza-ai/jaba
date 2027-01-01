# ژبه · What can Jaba do?

<p dir="rtl" lang="ps">په ژبه کښې په پښتو پروګرام ليکلے شئ. که پښتو کيبورډ نه لرئ، په انګرېزۍ تورو لفظ وليکئ او بيا د Tab تڼۍ کېکاږئ.</p>

**Jaba is a statically typed, general-purpose compiled language.** You can write a program in Pakistani Pashto, catch errors before it runs and build a native executable. A friend on a compatible system can run the executable without the Jaba compiler.

**Start here** · [Write one line](index.md#write) · [Use a Latin keyboard](input.md) · [Explore the language](reference.md) · [Compare performance](performance.md)

## Try the shopkeeper's puzzle

You start with twelve pens and sell three. A customer asks for ten more. Should your shop accept the order?

```jaba
پاتې = ۱۲ منفي ۳
که پاتې < ۱۰ نو
    وليکه("دومره مال نشته")
ګنې
    وليکه("سمه ده")
```

<details>
<summary>Check your answer</summary>
<p>You have nine pens, so the program prints <code>دومره مال نشته</code> (“there isn't enough stock”). Change <code>۱۰</code> to <code>۹</code>. The customer can now buy every last pen.</p>
</details>

Save this as `shop.jaba` and run `jaba wachalawa shop.jaba`. The development project in `examples/shop` handles a whole day of purchases and sales. It rejects a sale that would make stock negative.

## Which Jaba am I using?

| Edition | Best for | Important limit |
| --- | --- | --- |
| Browser practice | Explore lessons, check code, step through it, use temporary files and export a ZIP | A WebAssembly worker interprets checked instructions. It cannot build a native binary, use a native library or connect to your database. |
| [Public beta](beta.md) | Test the new collections, diagnostics, native optimizations and project examples | Unsigned prerelease. Use a separate directory and keep backups. |
| Stable v0.6.0 download | [Learn offline](index.md), build programs and try the examples bundled with the release | The archive targets Ubuntu 24.04 x86-64. Later features such as arrays of student records need a development build. |
| Development source on `main` | Try newer type rules, collections, tools and compiler improvements | Active development. Keep the Git revision with the compiler and its matching runtime. The version command can still say 0.6.0. |

To move a practice project to your computer, choose **Native tools**, download the ZIP and extract it into a fresh directory. Review the files, enter `practice` and run `jaba wagora`. Run `jaba wachalawa < stdin.txt` to replay the input. If a new feature is missing, check the [build instructions](development.md) and the example's required revision.

## Pick a project

| Project | What to try | Where to start |
| --- | --- | --- |
| Calculator or quiz | Add a bonus, change a pass mark or compare decimal prices | [Lessons](learn.md) |
| Command-line utility | Read input, fix a typo and process a text file | [Handling errors](errors.md) and [files](reference.md#files-paths-and-processes) |
| Student register | Keep absence, a zero mark and an ungraded pupil distinct | `examples/roster` on main |
| Shop inventory | Check the day's closing stock, including a rejected sale | `examples/shop` on main |
| SQLite and HTTP | Read classroom CSV, look up a mark and return JSON locally | [Classroom service](reference.md#classroom-csv-to-http) on a native host |
| Concurrent calculations | Start tasks, pass results through channels and handle cancellation | [Structured tasks](reference.md#structured-tasks) on a native host |
| Existing C, Rust or Python code | Start with the mean of three scores and check the supported types | [Interoperability](interop.md) on a supported host |
| Desktop graphics or audio | Prototype a small window or test a device with optional libraries | [Host requirements](reference.md#optional-windows-and-audio-devices) |

A small HTTP example covers much less than a production web framework. Mobile distribution, kernels, drivers and critical enterprise deployments lack established support. Keep learning data fictional. Test backup and recovery before trusting any application with real records.

## What happens when I press Build?

1. The scanner and parser turn your words and indentation into a program structure. Pashto and symbolic operators follow the same [precedence rules](reference.md#operators).
2. The compiler checks types, moves, borrows and result handling. It verifies which values are available on each path through the program. A mistake can point back to the [exact word to repair](errors.md).
3. The Rust compiler front end produces checked instructions. The native backend generates C17, then Clang compiles and links the program with the Rust runtime.
4. Generated code releases owned values when they leave use. Text and arrays can share immutable storage using reference counts. Mutating a shared array can require a copy. There is no tracing garbage collector.

These mechanisms automate cleanup. They still depend on correct runtime code, worker shutdown and foreign memory handling. Independent review remains open.

## Four design goals

- **Python's readability.** Read the [score lesson](learn.md#make-a-decision) aloud. The indentation follows the branches, and `جمع` performs addition. Beginner comprehension and recovery from mistakes still need participant testing.
- **Rust's memory safety.** The compiler rejects conflicting borrows and use after a move. Review of the runtime and foreign interfaces remains necessary.
- **C's speed.** Native compilation and checked arithmetic give promising loop results. [Measurements](performance.md) show where larger programs still spend time.
- **Go's productivity.** Use the CLI for creating, checking, building, formatting, testing and debugging projects. Editors are optional. Packaging and third-party libraries need more work.

## Maturity by area

The development build has **advanced beta** maturity. This is an engineering judgment about the work at `bae6de2`. The estimates below are subjective. They cannot measure code coverage, predict safety or establish a release date. Read each alongside the evidence and the open question.

| Area | Estimate | Evidence and remaining work |
| --- | ---: | --- |
| Syntax and grammar | 95% | Pashto keywords, indentation and word operators work. Review terminology with speakers. |
| Native compiler | 90% | Native tests pass on Ubuntu, Windows x64 and Intel macOS. Distribution differs by platform. |
| Type system | 85% | Inference, generics, records, traits and exhaustive matching work within the [documented limits](reference.md#compiler-limits). |
| Ownership and memory | 80% | Static checks and automatic cleanup work. Independent review is pending. |
| Diagnostics | 90% | Codes, locations and Pashto repair suggestions are tested. Usability needs observation. |
| Concurrency | 75% | Native tasks, channels, locks and cancellation have automated tests. Broader workloads need evaluation. |
| Standard library | 70% | Text, files, formats, collections and local services work with platform restrictions. |
| Package management | 65% | Manifests, dependency locks and offline workflows work. Distribution needs wider use. |
| Editor experience | 85% | Roman input, optional language server, REPL and debugging are available. Device and accessibility review remains. |
| Learning materials | 85% | Searchable offline lessons and browser exercises exist. Participant testing is pending. |
| Interoperability | 70% | C, Rust and Python examples cover selected types and hosts. |
| Optimization | 70% | Arithmetic and task medians improved. Parsing, arrays and Unicode workloads need more profiling. |
| Production readiness | 55% | Automated checks pass. Recovery, support and independent review remain open. |
| Third-party ecosystem | 10% | Early examples exist. Independent package adoption is largely unproven. |

## What would make a stable release?

The compiler revision passed 200 native executions and 110 Valgrind checks on Linux. Five jobs covered Linux, Windows, Intel macOS, browser practice and an extracted Ubuntu development package. These checks validate specific cases on those hosts.

Before a stable release, Jaba needs independent safety and package review, more real applications, tested upgrades and rollback, a compatibility policy, and decisions on signing and support. Feedback from Pakistani Pashto speakers and real-device accessibility checks are still pending. The [public beta](beta.md) is available separately from the stable **v0.6.0** download.

## License

Jaba’s original software and lessons use the Apache License 2.0 included in the kit as `LICENSE`. You choose the terms for your own programs. When you share an executable that includes runtime code, keep the license and applicable notices as explained in `LICENSING.md`. Third-party packages retain their own terms.
