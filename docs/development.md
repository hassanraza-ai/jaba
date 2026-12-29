# Build and test

Use Ubuntu 24.04 x86-64, rustup, Clang 18, build-essential, Python 3 with venv, GNU time and Valgrind. Run the following from the repository root. The first commands download pinned dependencies.

```sh
cargo fetch --locked
python3 -m venv /tmp/jaba-docs
. /tmp/jaba-docs/bin/activate
pip install -r docs-requirements.txt
cargo build --release --workspace --locked --offline
export PATH="$PWD/target/release:$PATH"
jaba wachalawa examples/score.jaba
```

## Review a change

Build the guide using `mkdocs build --strict` first. Run `scripts/check.sh` to format-check, lint, test the workspace, exercise the CLI and compare native runs. Find the offline guide in `dist/site`. Open `index.html`. Test the [first lesson](index.md) with a Latin keyboard.

## Review a candidate

Build the guide first. Run `scripts/package.sh` on a clean checkout with a populated Cargo cache. Use `scripts/review.sh` to extract the archive to a fresh directory and rerun the CLI, examples and memory checks. Preserve its checksum alongside the build revision and tool versions. Packaging and review are local operations. Tagging, publication and GitHub Pages deployment require a separate release decision.

## Scope

The Rust scanner, parser and type checker produce typed control flow. The backend emits private C17 source and links a Rust static runtime. Text and array handles share immutable backing storage using reference counts. Compiler checks control moves and arrange cleanup. The preview has no general-purpose garbage collector or stable foreign ABI. Runtime limits and diagnostics remain under review.
