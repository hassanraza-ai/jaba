# Jaba · ژبه

A compiled language in Pakistani Pashto. The first preview targets Linux x86-64 with a terminal-first workflow. [Milestone status](plan/v0.1.md) · [Specification](plan/spec.md) · [Design](PLAN.md)

```text
نوم = "حسن"
وليکه("سلام {نوم}")
```

## Development

On Ubuntu 24.04 install Clang 18, build-essential, Python 3 and Rust through rustup. The repository pins the Rust toolchain. Run `scripts/smoke.sh` to check the linker and workspace. Use `cargo build --workspace --locked` to build all components.

Reference smoke build: Ubuntu 24.04 x86-64, rustc 1.88.0, Cargo 1.88.0, Clang 18.1.3, GNU ld 2.42.
