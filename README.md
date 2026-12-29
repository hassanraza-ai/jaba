# Jaba · ژبه

**په پښتو کښې پروګرام وليکئ.** Jaba compiles Pakistani Pashto source into a native Linux executable. Write ordinary UTF-8 or use a Latin keyboard with the offline input tool. The first preview targets Ubuntu 24.04 x86-64.

```text
نوم = "حسن"
وليکه("سلام {نوم}")
```

[Read the guide](https://hassanraza-ai.github.io/jaba/) · [v0.1.0 release notes](https://github.com/hassanraza-ai/jaba/releases/tag/v0.1.0) · [Verification and known limits](plan/v0.1-review.md)

**Known issue in v0.1.0.** Reading an integer, character or Boolean after copying it can produce J5005. The fix is on main and the [v0.1.1 maintenance branch](https://github.com/hassanraza-ai/jaba/tree/maintenance/v0.1.1). The published archive below still contains the issue.

## Install the preview

On Ubuntu 24.04 x86-64, install `clang-18` and `build-essential` to build programs. Download the [Linux archive](https://github.com/hassanraza-ai/jaba/releases/download/v0.1.0/jaba-0.1.0-linux-x86_64.tar.gz) and [SHA-256 checksum](https://github.com/hassanraza-ai/jaba/releases/download/v0.1.0/jaba-0.1.0-linux-x86_64.tar.gz.sha256) into the same directory. Run the following commands there.

```sh
sha256sum -c jaba-0.1.0-linux-x86_64.tar.gz.sha256 &&
  tar -xzf jaba-0.1.0-linux-x86_64.tar.gz
cd jaba-0.1.0-linux-x86_64
export PATH="$PWD/bin:$PATH"
jaba wachalawa examples/score.jaba
```

Expect `حسن — 18`. Open `guide/index.html` for offline lessons or use the [Latin keyboard walkthrough](https://hassanraza-ai.github.io/jaba/input.html) to write your own program.

## Try the v0.6 development build from source

The main branch adds [named types, exhaustive matching, checked outcomes, decimals, borrowing and generic functions](plan/v0.2.md). It also includes [projects and tools](plan/v0.3.md), [C, Rust and Python adapters](docs/interop.md), [SQLite and HTTP](examples/classroom) and [headless reports](examples/chart). See the [roadmap and verification results](plan/roadmap.md) for the scope of each milestone.

The [development guide](docs/development.md) covers tasks and channels, the terminal debugger, REPL, migration previews, optional VS Code integration and the browser playground. Windows x64 and Intel macOS have passed the [desktop source-build suite](plan/v0.5.md). The [compiler experiments](plan/evaluations.md) are separate from the normal build. The download above is the original preview.

Install Rust through rustup, Clang 18, build-essential and Python 3. The workspace pins Rust 1.88.0. Fetch dependencies once, then build the compiler and its runtime together.

```sh
cargo fetch --locked
cargo build --workspace --release --locked --offline
export PATH="$PWD/target/release:$PATH"
jaba wagora examples/score.jaba
jaba jor kra examples/score.jaba --release -o ./score.out
./score.out
```

Expect `حسن — 18`. Change `۱۶` to `۱۵` and rebuild to try the other branch. The executable runs independently of Jaba. Run only programs you trust.

[First lesson](docs/index.md) · [Roman input](docs/input.md) · [Cookbook](docs/learn.md) · [Language and library](docs/reference.md) · [Errors](docs/errors.md)

## Contributing

Run `scripts/smoke.sh` for the toolchain check. [Verification](docs/development.md) covers the complete test suite, local site and packaging. The compiler uses Rust for the front end and runtime, lowers checked operations to C17 and calls Clang. The language checks ownership statically. Immutable backing storage for text and arrays uses reference counts and compiler-inserted cleanup. There is no tracing collector.

[Ecosystem](plan/v0.6.md) · [Desktop review](plan/v0.5.md) · [Specification](plan/spec.md) · [Design index](PLAN.md) · [Future releases](plan/roadmap.md). Desktop builds passed on Ubuntu, Windows and Intel macOS. The ecosystem review is in progress.
