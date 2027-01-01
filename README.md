# ژبه · Jaba

**په پښتو کښې پروګرام وليکئ.** Write a program in Pakistani Pashto. Compile it to a native executable. Send it to a friend with a compatible computer. They can run it without installing Jaba.

[**▶ Play with the code**](https://hassanraza-ai.github.io/jaba/playground/#score) · [First lesson](https://hassanraza-ai.github.io/jaba/) · [Type with a Latin keyboard](https://hassanraza-ai.github.io/jaba/input.html) · [Editor setup](editors/README.md) · [Download v0.6.0](#install-jaba-v060)

**[Install Jaba](https://hassanraza-ai.github.io/jaba/install.html)** · [Get v0.12.0-beta.2](https://github.com/hassanraza-ai/jaba/releases/tag/v0.12.0-beta.2) · [Setup and rollback](BETA.md) · [Pashto workbook](https://hassanraza-ai.github.io/jaba/playground/course/) · [Browser library catalog](https://hassanraza-ai.github.io/jaba/playground/catalog.html)

Beta 2 makes the first run simpler. Install a package for Ubuntu, Windows or macOS, open a new terminal and try [your first greeting](BETA.md#first-run). Keep your stable copy and use fictional data. The beta packages are unsigned and independent safety review is pending.

## Can Hassan pass with 16 marks? 🎒

The pass mark is 18. Read the first two lines before you bet against him.

```text
کار_وکړه حساب(نمرې، اضافه = 2)
    نمرې جمع اضافه

نوم = "حسن"
ټول = حساب(۱۶)
که ټول 18 يا زيات دے نو
    وليکه("{نوم} — {ټول}")
ګنې
    وليکه("بیا کوشش وکړه")
```

<details>
<summary><strong>Show me the answer</strong></summary>

**حسن — 18** 🎉

The function adds two bonus marks by default. `جمع` means “add”, `که` means “if”, and `ګنې` introduces the other branch. The comparison includes 18.

[Open the score exercise](https://hassanraza-ai.github.io/jaba/playground/#score), change `۱۶` to `۱۵` and press **Run**. You should see `بیا کوشش وکړه` (“try again”). Now see if you can get **20** without changing the bonus.

</details>

**Only have a Latin keyboard?** Open a [blank program](https://hassanraza-ai.github.io/jaba/playground/#blank), type `walika`, press **Tab** and add `("سلام دنيا")`. Press **Run** to greet the world in Pashto.

## Pick your next experiment

| Try this | What happens | Where |
| --- | --- | --- |
| [Count the marks](https://hassanraza-ai.github.io/jaba/playground/#marks) | Three scores, two identical numbers. Can you predict all three lines of output? | Browser |
| [Change a traffic light](https://hassanraza-ai.github.io/jaba/playground/#traffic) | Remove a case and see how the compiler catches it. | Browser |
| [Call another language](examples/bridge) | Calculate the same classroom average with Jaba, C and Rust. | Native Linux |
| [Run a class register](examples/roster) | Tell a zero apart from an absence, then undo a group of edits. | Native beta or development build |
| [Mind the shop](examples/shop) | Stock 12 pens, sell three, then try to sell ten. Does the stock count survive? | Native beta or development build |

The [playground](https://hassanraza-ai.github.io/jaba/playground/) checks your code and runs it in a WebAssembly sandbox. You can step through a program and export a project ZIP. Switch to native Jaba for packages, concurrency, SQLite, network access, system APIs and foreign calls.

## How much of a language is Jaba?

**Jaba is a working, statically typed, general-purpose compiled language.** We describe the development build as advanced beta in maturity. The [stable release is v0.6.0](https://github.com/hassanraza-ai/jaba/releases/tag/v0.6.0). The newer work on `main` is still under review for production use.

Jaba has its own grammar, parser, type system and ownership checks. The Rust compiler checks a typed intermediate representation, generates C17 and invokes Clang to link the program with Jaba's runtime. You write Pashto all the way down to the last line of your program.

| What we want to learn from | What you can try today | Where we still need evidence |
| --- | --- | --- |
| Python's readability | Indented blocks, inferred types and Pashto words for operators | How easily new Pashto speakers can predict output and fix mistakes |
| Rust's memory safety | Move and borrow checks, checked results and automatic cleanup | Independent review of ownership, workers and foreign buffers |
| C's speed | Native executables, checked arithmetic and optimized scalar copies | Faster collections, parsing and larger applications |
| Go's productivity | One CLI for projects, builds, testing, formatting and debugging | Easier distribution and more third-party packages |

<details>
<summary><strong>How mature is each part?</strong> Open the full assessment</summary>

These are subjective engineering estimates for the development snapshot at [bae6de2](https://github.com/hassanraza-ai/jaba/commit/bae6de2f466f269c833ed7ed1cb1166db99a2857). They reflect perceived maturity. They cannot measure test coverage or safety, or predict a v1.0 date. The [guide explains the evidence and gaps](https://hassanraza-ai.github.io/jaba/status.html).

| Area | Estimate | What to look at |
| --- | ---: | --- |
| Syntax and grammar | 95% | [Grammar](plan/spec-grammar.md), names and operator rules |
| Native compiler | 90% | [Checked lowering](crates/codegen) and standalone executables |
| Type system | 85% | Records, alternatives, exhaustive matching, generics and traits |
| Memory management and ownership | 80% | [Moves and loans](plan/ownership-checks.md), reference counts and cleanup |
| Errors and diagnostics | 90% | [Pashto explanations](docs/errors.md), positions and suggested corrections |
| Concurrency and asynchronous work | 75% | [Tasks](examples/tasks.jaba), channels, locks and cancellation |
| Standard library | 70% | [Text, collections, files, formats and services](docs/reference.md) |
| Package management | 65% | Manifests, locked dependencies and offline builds |
| Editor experience | 85% | [Editor support](editors/README.md), language server, REPL and debugger |
| Learning materials | 85% | [Lessons](docs/learn.md), offline search and [workbook](course) |
| Interoperability | 70% | [C, Rust and Python adapters](docs/interop.md) with host and type restrictions |
| Performance optimization | 70% | [Reproducible measurements](plan/quality/optimization.md) |
| Production readiness | 55% | [Review, recovery and distribution](plan/quality/decision.md) still open |
| Third-party ecosystem | 10% | Early examples and packages, few independent adopters |

</details>

<details>
<summary><strong>Could I build my next project in it?</strong></summary>

**A good fit today** includes calculators, teaching exercises, command-line tools, file processing, bounded inventory and school projects. Native examples also cover [SQLite and HTTP](examples/classroom), [worker tasks](examples/tasks.jaba) and [interoperability](examples/bridge).

**Try a prototype first** for graphical applications, web services and projects that depend on a specific database, system library or device. A [window example](examples/window) and HTTP tools cover individual operations. Full desktop and professional web frameworks are still early.

**Choose a proven platform for now** for mobile deployment, kernels, drivers and critical enterprise systems. Jaba has no established support story for those uses. Keep real records backed up and use fictional data while learning.

</details>

<details>
<summary><strong>How fast is it?</strong> See Jaba alongside C, Rust, Go and Python</summary>

Median time in microseconds per checked request, lower is faster. One Ubuntu runner, four logical CPUs, three warmups and 30 samples per workload. The compiler was built from `bae6de2`. These numbers describe that development build.

| Request | C | Rust | Go | Python | Jaba |
| --- | ---: | ---: | ---: | ---: | ---: |
| Integer loop | 66.86 | 67.32 | 69.04 | 509.58 | **63.53** |
| Unicode text | 27.13 | 35.59 | 39.81 | 48.49 | **21.53** |
| Array | 8.21 | 32.44 | 32.04 | 113.19 | **88.01** |
| Parse file | 98.86 | 43.74 | 75.07 | 172.76 | **377.68** |
| Four tasks | 156.73 | 142.65 | 89.87 | 2062.55 | **501.79** |
| School report | 57.21 | 44.45 | 56.98 | 146.46 | **320.32** |

The integer loop was close to C on this machine. The school report took about 5.6 times as long. Separate comparisons with the earlier Jaba compiler found faster arithmetic and tasks, mixed array and parsing results, and a small text slowdown under fixed CPU placement. See [how to read the numbers](https://hassanraza-ai.github.io/jaba/performance.html), [raw samples](plan/quality/payload-host.json) and [reproduction steps](benchmarks/README.md).

</details>

## Installed beta 2?

Give your new install a two-command checkup. Open a fresh terminal, run `jaba حالت --native` (or `jaba halat --native`), then try `jaba editor`. If the editor list is empty, you can still [make a project and run it](docs/development.md#first-run-after-installing-a-development-kit).

Prefer a window? The [desktop manager](docs/development.md#optional-desktop-manager) previews your setup and lets you inspect a file before running it. The optional manager script needs Python with Tk. [Check the beta instructions](BETA.md) for portable archives and rollback. See the [installation checklist](plan/install/README.md) for tested platforms and remaining work.

## Install Jaba v0.6.0

On **Ubuntu 24.04 x86-64**, install `clang-18` and `build-essential`. Download the [Linux archive](https://hassanraza-ai.github.io/jaba/downloads/jaba-0.6.0-linux-x86_64.tar.gz) and its [SHA-256 file](https://hassanraza-ai.github.io/jaba/downloads/jaba-0.6.0-linux-x86_64.tar.gz.sha256) into the same directory. In that directory, run

```sh
sha256sum -c jaba-0.6.0-linux-x86_64.tar.gz.sha256 &&
  tar -xzf jaba-0.6.0-linux-x86_64.tar.gz &&
  cd jaba-0.6.0-linux-x86_64 &&
  export PATH="$PWD/bin:$PATH" &&
  jaba wachalawa examples/score.jaba
```

Look for `حسن — 18`. Open `guide/index.html` for the offline lessons included in that release. If you're upgrading from v0.1.0, rebuild with the matching compiler and runtime. This fixes the old J5005 fault after copying an integer, character or Boolean.

## Build v0.6.0 from source

Choose the [v0.6.0 tag](https://github.com/hassanraza-ai/jaba/tree/v0.6.0) for the published language or a separate checkout of `main` for newer features such as arrays of student records. Both may report 0.6.0. Record `git rev-parse HEAD` and keep each compiler with the runtime built beside it.

Install Rust through rustup, Clang 18, build-essential and Python 3 on Ubuntu. The workspace pins Rust 1.88.0. From your chosen checkout, run

```sh
cargo fetch --locked
cargo build --workspace --release --locked --offline
export PATH="$PWD/target/release:$PATH"
jaba wagora examples/score.jaba
jaba jor kra examples/score.jaba --release -o ./score.out
./score.out
```

Windows x64 and Intel macOS have also passed [development source-build checks](plan/quality/optimization.md#integrated-checks-at-bae6de2). Run only programs you trust.

## Help shape Jaba

Try changing a [lesson](docs/learn.md) in your own words. If an error is hard to understand, share a tiny example, the command you ran, the result you expected and the build revision. Leave private data out.

The next priorities are independent safety review, collection performance, deeper libraries, package distribution, real applications, compatibility and feedback from Pashto speakers. Signing, support and recovery still need decisions before a stable release. See the [readiness plan](plan/quality/README.md) and [release checklist](plan/v1.0.md).

[Build and test](docs/development.md) · [Specification](plan/spec.md) · [Design index](PLAN.md) · [Roadmap](plan/to-1.0.md) · [Compiler experiments](plan/evaluations.md)

## License

Jaba’s original code, examples and teaching materials use the [Apache License 2.0](LICENSE). You choose the license for your own programs. See [what to include when sharing a compiled program](LICENSING.md#programs-you-write).
