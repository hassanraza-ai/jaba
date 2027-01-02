# Build and test

For the **public beta** use the `v0.12.0-beta.2` tag. In the build command below add `--features jaba/public-beta`. Check for `Jaba 0.12.0-beta.2` with `jaba --version`. See the [beta setup and rollback guide](beta.md).

**Choose a checkout first.** Use the `v0.6.0` tag to match the public Linux archive. Use a separate checkout of `main` for development features such as arrays of named records. Run `git rev-parse HEAD` and keep the result with the compiler and its runtime. Both editions can report 0.6.0. [Compare editions](status.md#which-jaba-am-i-using) or [read the latest measurements](performance.md).

Use Ubuntu 24.04 x86-64, rustup, Clang 18, build-essential, libasan8, libubsan1, Python 3 with venv, GNU time, Valgrind, OpenSSL and the fonts-dejavu-core and fonts-noto-core packages. Run the following from the repository root. The first commands download pinned dependencies.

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

The Rust scanner, parser and type checker produce typed control flow. The backend emits private C17 source and links a Rust static runtime. Text and array handles share immutable backing storage using reference counts. Compiler checks control moves and arrange cleanup. Jaba v0.6.0 supports a versioned foreign interface. Its first Linux implementation remains experimental. Runtime limits and diagnostics remain under review.

## Add a library to your project

Inside a new project, create `vendor/math/src`. Save the following as `vendor/math/jaba.toml`.

```toml
[package]
name = "math"
version = "1.0.0"
compiler = "0.6.0"
entry = "src/lib.jaba"
```

Save this library in `vendor/math/src/lib.jaba`.

```text
ښکاره برخه math
ښکاره کار_وکړه twice(x: پوره شمېره)
    x + x
```

Write `راوړه math` and then `وليکه(math.twice(6))` on separate lines in the project's `src/main.jaba`. Run the commands below. The last command prints 12.

```sh
jaba shamil_ka math --path vendor/math --version '^1'
jaba wagora --locked --offline
jaba wachalawa --locked --offline
```

Keep `jaba.toml`, `jaba.lock` and the local library in version control. Change the library, then run `jaba تازه_کړه --offline` to refresh its checksum. Remove the import and call before using `jaba لرې_کړه math` to remove the dependency.

| Command | Roman input | Purpose |
| --- | --- | --- |
| `شامل_کړه` | `shamil_ka` | Add a named library |
| `لرې_کړه` | `lare_ka` | Remove it |
| `تازه_کړه` | `taza_ka` | Refresh the lock and cache |
| `خپور_کړه` | `khpor_ka` | Preview the files for publication |

For a GitHub package use `--github owner/repo --rev main` instead of a path. For a registry package set `JABA_REGISTRY` to a compatible HTTPS registry or local mirror and give the version requirement. Remote operations use Python 3.11 or newer. Jaba has no default hosted registry yet. Cache files live under `JABA_CACHE` or `~/.cache/jaba`.

J6025 means the lock is missing or stale. J6026 identifies a missing cached package. J6028 shows which two requirements conflict. J6029 means the cached source changed. Restore trusted copies of the dependencies before building again. Review lock changes before running third-party code.

### Rehearse a private registry on main

These commands need a development build from `main`, Python 3.11+ and a trusted directory. They are for testing Jaba libraries. They do not update the compiler. The beta 2 download predates this workflow.

Start in the repository root, with the development `jaba` on PATH. Use the same shell throughout. This Ubuntu example works on a temporary copy and needs no network or access token.

```sh
work=$(mktemp -d)
cp -R examples/package-client "$work/demo"
export JABA_REGISTRY="$work/registry" JABA_CACHE="$work/cache"
mkdir -m 700 "$JABA_REGISTRY"
export JABA_OPERATOR=keeper
cd "$work/demo/original"
cat > jaba-package.toml <<'END'
authors = ["Jaba contributors"]
source = "examples/package-client"
license = "Apache-2.0"
targets = ["any"]
END
cp jaba-package.toml ../current/
cp jaba-package.toml ../summary/
jaba khpor_ka --dry-run
jaba khpor_ka --private
jaba zerma laton marks
```

Expect `jaba.toml` and `src/lib.jaba` in the preview. Review those files and the metadata before writing. The sidecar supplies index metadata only. Use the actual authors, a source location without credentials, the applicable SPDX license and tested targets for your own library. `any` means portable source. You can limit new selection to host identifiers such as `linux-x86_64`, `macos-aarch64`, `macos-x86_64` or `windows-x86_64`. The compiler requirement in `jaba.toml` is a minimum.

Install a dependency for the report library, publish the report and run the reader. In an existing project without a dependency entry, use `jaba shamil_ka marks --version '^1'` to add one.

```sh
cd "$work/demo/summary"
jaba taza_ka
JABA_OPERATOR=reporter jaba khpor_ka --private
cd ../client
jaba taza_ka
jaba wachalawa --locked --offline
cp jaba.lock "$work/working.lock"
cd ../current
jaba khpor_ka --private
cd ../client
jaba taza_ka --dry-run
```

The reader prints `marks 1.0.0 — ټول 80`. The preview shows both versions, sources and digests. It may populate the cache. It leaves the manifest and lock untouched. Apply only after review, then test the new graph.

```sh
jaba taza_ka
jaba wachalawa --locked --offline
jaba zerma band_ka marks 1.1.0 "check report totals"
jaba taza_ka --dry-run
jaba zerma tarikh marks
jaba zerma bya_ka marks 1.1.0 "verified totals"
jaba zerma tarikh marks
```

Expect `marks 1.1.0 — ټول 80` after updating. While 1.1.0 is withdrawn the preview selects 1.0.0. Existing locks still work with intact cached sources. Notify consumers separately about unsafe versions. A withdrawal cannot recall copies.

| Pashto | Roman | Result |
| --- | --- | --- |
| `زېرمه لټون` | `zerma laton [TEXT]` | Search names and print matching index records as JSON, one per line |
| `زېرمه بند_کړه` | `zerma band_ka NAME VERSION REASON` | Exclude a version from new selection |
| `زېرمه بيا_کړه` | `zerma bya_ka NAME VERSION REASON` | Verify the original archive and restore selection |
| `زېرمه تاريخ` | `zerma tarikh NAME` | Read the ordered actions, operators, timestamps, reasons and digests |

**Operator checklist**

- Grant write access only to a trusted maintainer. `JABA_OPERATOR` is a disposable audit label. Anyone with write access can change it or rewrite the records. Use OS permissions and an independent backup. No public registration is open.
- Back up the registry, manifest, lock and cache before updating. On J6023 check the path, metadata, owner, digest and writer status. Never edit a digest to force acceptance. On J6028 inspect constraints and search for withdrawn or incompatible releases. A failed refresh keeps the old lock. To undo this exercise's successful update, copy `"$work/working.lock"` back to `jaba.lock` and rerun with `--locked --offline`.
- After a stopped writer, pause all writes, preserve a copy and compare the index, audit and archive to the backup. Remove the package's `.writing` directory only when the writer is gone. If the archive landed before the index, retry with identical files. For any mismatch, restore the verified directory or publish a fresh version. The index and audit share a 256 KiB limit. Stop and archive the mirror before reaching it.
- Keep reasons and metadata free of secrets. Review identity, confusing names, ownership disputes, access and hosting before sharing any service. A local label and digest do not establish a publisher's identity.

## A terminal workflow without an editor plugin

Try the following inside `examples/school` from the release archive or checkout.

```sh
jaba singar_ka --check
jaba kara_ka
jaba wazmoya
jaba sanaduna
```

| Pashto command | Purpose |
| --- | --- |
| `سينګار_کړه` | Format source in place. Add `--check` for a read-only check that lists files needing changes |
| `کره_کړه` | Lint source. J6101 asks for a documentation comment on a public declaration. J6102 identifies a mutable binding with no apparent update |
| `وازمويه` | Run trusted tests in file order using the project's modules and dependencies. An optional `.stdout` file gives the exact expected output, including the last newline |
| `سندونه` | Generate `jaba-api/index.html` from public signatures and preceding `##` documentation comments. Open the file locally in any browser |

The formatter adjusts spacing around common operators, trims trailing spaces and adds a final newline. It compares the tokens before writing. It leaves indentation, quoted text and the original digit family intact. Pass a single file to format, lint or document only that file. The linter looks at spellings and later assignments, so it cannot always distinguish variables with the same name in different scopes. Use `jaba wagora` for full type and ownership checks.

To test a new case, create `tests/bonus.jaba` with an import and a call. Put the expected output in `tests/bonus.stdout`. An unexpected result, compile failure or runtime error fails the suite. The test command executes native code with your permissions. Only run projects you trust.

## Use an optional language server

Configure a compatible editor to start `jaba khidmatgar` or `jaba خدمتګار` over standard input and output. Associate it with UTF-8 files ending in `.jaba`. Choose the folder containing `jaba.toml` as the workspace root for project checking. The server reads the existing package lock without fetching dependencies.

The development server accepts full or incremental updates, including unsaved edits. It negotiates UTF-8, UTF-16 or UTF-32 positions, defaulting to UTF-16. The tagged v0.6.0 compiler uses UTF-16 and full updates. It reports compiler codes, suggests Roman spellings and Pashto keywords, follows imported declarations and returns formatter edits. The client chooses when to apply edits. The development build uses compiler bindings for local navigation, including shadowing, and can preview checked renames. When a program does not type-check, navigation can fall back to declaration spellings. Review changes before applying them. A module outside the entry's import graph receives single-file checking.

To compare a saved file against the terminal, use `jaba wagora file.jaba --diagnostics=machine`. For a project, omit the path. An editor line starts at zero. The terminal displays one-based lines and columns and includes the UTF-8 byte range. A character such as 👋 occupies two UTF-16 code units. Compare the highlighted text and diagnostic code.

## Debug a program in the terminal

Run `jaba palatana examples/score.jaba` or `jaba پلټنه examples/score.jaba`. Omit the path to debug the current project. The compiler checks the source, builds a temporary native executable and stops before the first statement. Try the following commands one at a time.

| Command | What to expect |
| --- | --- |
| `b 6` | Set a breakpoint on line 6 of the current file. Use `b حساب.jaba:8` to select another file. |
| `c` | Continue to line 6. |
| `p نوم` | Inspect the current name. It should be حسن. |
| `s` | Step into the calculation on line 3. |
| `p نمرې` | Read the parameter value 16. |
| `ګام` | Step back to the caller at line 7. |
| `وښيه ټول` | Read the computed total 18. |
| `دوام` | Continue until the program prints حسن — 18 and exits. |

Use `clear` or `لرې` to remove breakpoints, `q` or `بس` to quit and `?` for help. The debugger accepts `ودرېږه` for `b`. Breakpoints stop at executable statements on the main thread. Inspect live local values and parameters in the current function. Lists show up to 20 items. Inspection is read-only. Debugger prompts use stderr. Commands and program input share stdin, so enter commands only at the debugger prompt. Debugging executes your code with the same privileges as running it.

## Try expressions

Start `jaba tamreen` or `jaba تمرين`. Enter each line separately. The second line prints 39 and the last line prints 13.

```text
نمرې = [12، 15، 12]
مجموعه(نمرې)
مجموعه(نمرې) / اوږدوالے(نمرې)
```

Use `:begin` and `:end` for an indented block. Enter a function definition separately from calls. For example, enter these lines in the same session to print 17.

```text
:begin
کار_وکړه زياتول(n: پوره شمېره) -> پوره شمېره
    n + 2
:end
زياتول(15)
```

Use `:reset` to clear the session and `:quit` to exit. The Pashto forms are `:پيل`, `:ختم`, `:بيا` and `:بس`. Each executable submission compiles to a new native program. Earlier calls run only once. Whole numbers, decimals, text, characters, Booleans and flat lists survive successful submissions up to 16 MiB of encoded state. Moving a value removes the old binding. Errors keep the previous values. Effects outside the session, such as file writes, still happen. Program stdin is closed. Use a source file for interactive input, references across statements in separate submissions, user-defined record state and task handles.

## Upgrade an older project

Run `jaba badlawal` or `jaba بدلول` in its root to see proposed edits without writing. A project with dependencies needs its offline cache and a valid lock. Review the preview and select a rule.

- `jaba badlawal --apply compiler` updates the required compiler version in the manifest and refreshes the existing lock's manifest digest. Package versions stay pinned.
- `jaba badlawal --apply bool` optionally standardizes Boolean literals under `src` to `سم` and `ناسم`. All approved spellings remain valid. Strings and comments are preserved.
- `jaba badlawal --apply all` selects both rules.

The tool checks the candidate entry and its imports in memory before writing. Keep changes under version control and rerun `jaba wazmoya` to check project-specific behavior.

### Trying v0.7 development code with a v0.6 project

The stable compiler is v0.6.0. The public beta reports 0.12.0-beta.2. The ordinary development CLI reports 0.6.0. Keep the build revision with each compiler and its matching static runtime. Put each pair in its own directory. Run the new CLI by its full path and rebuild executables from source.

1. Keep a backup of the original project, manifest, lock, data and old toolchain. Create a working copy without generated executables. Work offline with the dependency cache populated.
2. In the copy run `jaba wagora --locked --offline`, `jaba wazmoya --locked --offline` and `jaba wachalawa --locked --offline`. Compare output with your existing build using the same input. If a project has no lock, generate one in a copy with its original compiler using `jaba taza_ka --offline` first.
3. Preview `jaba badlawal`. A project already pinned to 0.6.0 can have no compiler edit. A successful check does not require adopting the new syntax. Only use a selected migration rule on the working copy. Rerun the tests before keeping the changes.
4. Keep old readers in mind. The v0.6 compiler cannot consume the new syntax. To return to it, reopen the backup with the original compiler and runtime. There is no automatic conversion from a typed collection or closure to v0.6 source.

| Existing code | Development option | What to verify |
| --- | --- | --- |
| Parallel lists of names and marks | A list of records with an attendance alternative | A zero mark, absence and ungraded pupil produce different reports |
| Flat array | Nested rows, tuples and generic records | Give an empty row a type. The limit is four array levels |
| Dictionary from text to integer | Typed dictionaries and sets | Check the missing-key case and the documented iteration order |
| Separate filtering functions | A typed function or explicit closure | A borrowed capture stays local. Copy or transfer a capture that must leave the function |
| One arm per alternative | Nested payloads and guards | Add an unguarded fallback for every remaining combination |
| Text length and selection | Explicit UTF-8 byte and scalar operations | Grapheme selection still keeps a letter and its combining marks together |

To try the school report, build from the repository root as above and run the following in the same shell. The example uses fictional records and only changes its in-memory copy.

```sh
cd examples/roster
report=$(mktemp)
jaba wachalawa < commands.txt > "$report"
diff -u session.txt "$report"
rm -- "$report"
```

For an offline compatibility check on Ubuntu 24.04 x86-64 with Python 3.12, put the original Linux archive in `dist`. From the repository root run `python3 tests/upgrade07.py target/release/jaba dist/jaba-0.6.0-linux-x86_64.tar.gz`. It checks the archived release digest, runs each standalone example under both optimization settings, compares outputs and exercises a locked school project in a temporary directory. This covers the packaged samples. Check your own dependencies and application data separately.

## Optional editor and browser

The VS Code extension starts `jaba khidmatgar` for completion, diagnostics, formatting and definitions. See `editors/vscode/README.md` for local packaging. The six command-palette actions launch the same tools used in the terminal.

### Practice on GitHub Pages

Choose **Practice** in the online guide. Pick one of 15 exercises or **New program**. Try the first challenge by changing `۱۶` to `۱۸` and pressing **Run** or Ctrl+Enter (Cmd+Enter on Mac). The expected result is `حسن — 20`. A matching output earns a check. See [keyboard input](input.md) to use a Latin keyboard.

- **Check** verifies the entry and its imports. **Format** edits the active source. Follow an error to its file and line.
- **Step** replays the program up to the next statement and shows the local values before it executes. **Run** starts afresh. Use **Stop** to cancel.
- Enter one line per read in **Input** before running. Use **+** for a module or data file. In **Two modules**, change the limit in `حساب.jaba`. In **Score report**, edit `scores.csv`.
- Each run starts from a fresh copy of the project. Download any generated data from **Files** before another run or edit. Drafts include your input and editable files in this browser's local storage. Keep secrets out. Save a copy on shared devices and reset the lesson afterwards.
- Download the current file, or choose **Native tools** and download the project ZIP. Extract it into a new directory. Review the source, enter `practice` and run `jaba wagora` followed by `jaba wachalawa < stdin.txt` in a Linux shell. For interactive input omit the redirection. Generated outputs are separate from the ZIP.

The website uses the same scanner, module loader, type and ownership checks and formatter as the compiler. A WebAssembly worker interprets checked instructions. It supports local modules, records, enums, generics, decimals, arrays, borrowing, text, many library functions and temporary files. Each project may have 32 flat files. Allow 64 KiB each for project contents, standard input and output. Runs have 64 MiB of WebAssembly memory, 200,000 execution steps, 96 call frames and three seconds. Reduce the workload on J6501. J5008 indicates excessive call depth.

For native builds, packages, concurrency, network access, SQLite, system APIs and foreign calls use the installed compiler. J6502 identifies operations that require this switch. The **Native tools** dialog also links to GitHub Codespaces. Choose the main branch and an x86-64 host, then upload the ZIP yourself. The dev container installs the pinned Ubuntu compiler and Clang. GitHub sign-in is required and usage may cost money. Optional providers and physical devices depend on your environment.

### Will this program run here?

Choose **Check** and open **Library calls** in the output panel. Select a file and line to move the cursor there, or follow the Pashto call name to its [catalog entry](library.md). The list includes calls in branches you have not run. A successful check means that the program type-checks. It can still need a native service when it runs.

- **Shared** operations use the same language rules and expected results within practice limits.
- **Virtual** operations use this run’s data. Input comes from the Input tab. Command arguments are empty and the platform is `browser-wasm32`. List files with `"."`, write a flat data filename and download the result before editing or running again.
- **Native** operations such as `وخت.اوس()` need installed Jaba. Practice reports `J6502` at execution. Use **Native tools** to export, inspect your project, then run `jaba wachalawa` inside the extracted project with the required provider. A native program may access files and services on your machine.
- **Unavailable** facilities outside the catalog, including unsupported host operations, also stop with J6502. The worker has no access to the host filesystem, network, processes or credentials.

### Keep a copy for offline work

On HTTPS or localhost open **Offline** and choose **Save or update offline copy**. The short ID in the footer identifies the practice build. Wait until it matches the ready copy in the dialog. The offline **Guide** link stays inside this practice version. The workbook, catalog, editor, execution worker and runtime travel with it.

Export your project ZIP before switching versions. Close other practice tabs, then apply the update. Practice verifies the files before activation. If an update is interrupted, the current version stays available. After two complete P5 installs, **Switch to previous copy** verifies that copy again before loading it. Switch again to return. A pre-P5 cache has no rollback record. The browser can evict cached files, so keep a separate backup. **Clear offline copy** removes the cached versions. It leaves project drafts alone.

If browser storage is blocked, the editor can still run programs in memory. Download your ZIP before you leave. Imported ZIPs must pass path, file count, size, encoding and integrity checks. Review the preview before saving a separate project. Canceling or failing the import leaves the original project in place.

### Build the practice site

From a current source checkout with Rust, Python 3, Node.js 22 and npm installed, run the following.

```sh
rustup target add wasm32-unknown-unknown
cargo fetch --manifest-path playground/engine/Cargo.toml --locked
npm ci --prefix playground --ignore-scripts
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install -r docs-requirements.txt
scripts/playground.sh
node tests/practice.mjs
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist/playground
```

Open the loopback address in the terminal. The local server serves static files only. Practice includes the guide in its offline bundle. To stage the whole site, run `mkdocs build --strict`, then `python3 scripts/pages.py` and serve `dist/pages` instead. For documentation changes alone, `python3 scripts/pages.py --guide-only` stages just the guide. Keep the existing `playground/` and `downloads/` directories when publishing it. The public deployment keeps verified release downloads alongside these files.

## Optional library lab

Use a writable copy of `examples/lab`. These examples were tested on Linux x86-64 with CPython 3.12. From the repository root, run the following with the v0.6.0 compiler on PATH. Use the Ubuntu package `fonts-noto-core` for the report. Set `JABA_REPORT_FONT` to a Naskh font file to change the typeface.

```sh
python3 -m venv /tmp/jaba-providers
. /tmp/jaba-providers/bin/activate
pip install -r examples/lab/requirements.txt
cd examples/lab
jaba jor kra --release
./lab matrix
./lab model
./lab report
```

Keep the provider files in place. The binary records the adapter path. A Python worker imports only the dependencies for your selected command. To install offline, prepare wheels in advance and use `pip install --no-index --find-links /path/to/wheels -r requirements.txt` in the lab directory.

| Command | Expected behavior |
| --- | --- |
| `./lab hmac` | Computes the public HMAC-SHA-256 test case from RFC 4231 §4.2 with the standard Python provider. The embedded key is public test data. |
| `./lab matrix` | Prints 11 · 11 · 4. Native vector arithmetic and the first cell of a NumPy matrix product agree. Try `./lab mismatch` to see the dimension error. |
| `./lab report` | Creates a new `report` directory with a raster PDF and a right-to-left workbook with a sum of 39. Refuses an existing directory. |
| `./lab image input.png` | Prints dimensions and color mode and creates `gray.png`. Use a local PNG or JPEG of at most 16 million pixels. |
| `./lab model` | Loads the included two-input ONNX regression and prints 13.5. Try `./lab shape` to see both expected and supplied dimensions. |
| `./lab web 8123` | Opens a short-lived demonstration on the loopback interface. Visit the root page and submit a Pashto name or run `./lab send 8123 حسن` in another terminal. One submission ends the example. |

Use the separate [window example](reference.md#optional-windows-and-audio-devices) to practice Latin-keyboard completion. The project source includes provider comparisons and license notes in `plan/extensions.md`.

## Other desktop source builds

The desktop matrix passed on Windows Server 2025 x64 and macOS 15 Intel. Install the pinned Rust toolchain and Python 3.10 or newer for the Python checks. On macOS use Apple Clang from the developer tools. On Windows use the Rust MSVC target and LLVM Clang in the x64 Visual Studio developer prompt with the Windows SDK loaded. Run `cargo build --workspace --release --locked`. Keep the static runtime next to the compiler. The Windows files are `jaba.exe` and `jaba_runtime.lib`. The macOS files are `jaba` and `libjaba_runtime.a`.

Windows builds append `.exe` to executable paths that lack it. Shared library bundles use `jaba.dll` and its import library on Windows, `libjaba.dylib` on macOS and `libjaba.so` on Linux. Recompile a bundle on its target platform. The Linux archive and optional Linux GTK and SDL helpers have separate checks.

## Inspect slot ownership on Ubuntu

Run `scripts/slots.sh` from the repository root with the native build prerequisites above. It builds a temporary matching compiler and runtime pair using the optional `slot-metrics` feature, restores the ordinary workspace build and compares a synthetic 256-pupil report and a bounds fault. Use `scripts/slots.sh --samples /tmp/school.json` to collect 30 timings per mode after three warmups. Choose a new output path.

Set `JABA_NO_SLOT_OPT=1` when compiling for the original slot handling. The interactive debugger always uses it. Only the instrumented runtime reports counters when an executable runs with `JABA_SLOT_METRICS=1`. Its standard error summarizes the main thread's slot allocations, releases, copy and drop calls, explicit deep copies, peak simultaneously live slots and the highest reference count observed when storing shared data. These counts describe runtime slots. Operating system memory is measured separately using GNU time on the ordinary executable.

## Repeat checks and builds in one project

From a project containing `jaba.toml`, run `jaba jor kra --session`. Enter one request per line. This experimental mode is available in development builds.

| Request | Operation |
| --- | --- |
| `وګوره` or `wagora` | Resolve, parse and check the project. |
| `جوړ کړه` or `jor kra` | Check and build the normal project executable. |
| `جوړ کړه --release` or `jor kra --release` | Build it with optimization. |
| `بس` or `bas` | End the session. EOF also exits. |

Add ` --locked` at the end of a check or build to require an up-to-date lock. Dependencies are resolved offline. A request never runs the resulting program. Each check or build prints one line of JSON. `ok` reports success. Look for `diagnostics` or `error` on failure. `reuse_check` means an identical resolved program was previously checked. `reuse_build` is null for checks and true only for a verified executable reused from this session. Try the same build twice, edit a module, then build again.

Only the most recent successful result is retained in memory. The module cache reuses unchanged text and linked tokens. An edit invalidates whole-program type checking. Use separate processes for different projects. Restart after replacing tools, system headers, SDKs or linker inputs. This prototype assumes a stable host toolchain during a session. Ordinary one-shot builds remain the reference. Preserve any locally edited executable under another name before rebuilding.

## First run after installing a development kit

<p dir="rtl" lang="ps">نوی ټرمينل خلاص کړئ او د ژبې حالت وګورئ. د خپل پروګرام دپاره يو بېل فولډر جوړ کړئ.</p>

With beta 2 or a new development package, open a fresh terminal in a writable folder and try

```sh
jaba --version
jaba halat --native
jaba naway salam
cd salam
jaba wachalawa
```

Look for **سلام دنيا**. The compiler only needs its matching runtime and host build tools. No Python or editor plugin is needed for this exercise. `jaba حالت` checks the runtime and looks for Clang. Add `--native` to test the linker and SDK with a private greeting. It never runs the open project. A PATH warning means a bare command could select another compiler. Compare `jaba halat --show-paths` with the executable selected by your editor.

### Connect an editor

Run `jaba editor` to see client commands and hints for desktop-only installations. A menu entry alone does not confirm the connection. Preview the paths, connect and restart the editor. For example, with Neovim 0.11 or newer

```sh
jaba editor neovim
jaba editor neovim --connect
```

Use `helix`, `vim`, `emacs` or `sublime` for their default profiles. Use `--disconnect` to remove an unchanged connection. Setup refuses to overwrite your files. Use your regular account. With the private VS Code or VSCodium extension, set the user-level `jaba.compilerPath` if more than one kit is installed. Open trusted projects only. A plain UTF-8 editor and `jaba wagora` are always an option.

### Check the terminal and editor agree

These Linux checks cover development builds. For the full test record see `plan/production/p8-results.md` in the source tree. You can debug a trusted project from its folder with `jaba palatana` in any terminal.

| Editor | What you can use |
| --- | --- |
| VS Code 1.102.3 and VSCodium 1.143.17232 | Private extension 0.6.5 with completion, fixes, rename, formatting, project tasks and graphical debugging |
| Neovim 0.11.5 and Helix 25.07.1 | Language server diagnostics and formatting. Use the terminal for builds |
| Vim 9.1 | Syntax, `:make` and quickfix |
| Emacs 29.3 | Jaba mode and Eglot diagnostics |
| Sublime Text 4215 and Zed 1.33.0 | File support and diagnostics through a separate LSP package or private Zed component. Sublime host evidence comes from an earlier build |
| IntelliJ IDEA and PyCharm | Manual External Tools commands only. No IDE version verified |

1. In a fresh terminal run `jaba halat --native`. In VS Code or VSCodium choose **Jaba: Show compiler and project**. Check the executable and project folder. If you have multiple kits, select the absolute executable path in your user settings and choose **Jaba: Restart language server**.
2. In a trusted scratch file, type `walika`, invoke completion and accept `وليکه`. Undo once to restore the Roman word. Typing inside a string or comment keeps the text literal.
3. For a saved project with dependencies, run `jaba wagora --locked --offline`. A missing cache entry needs a trusted copy of the dependency. Opening the project in an editor does not download it. Restricted workspaces allow ordinary text editing while the extension stays inactive.
4. In private extension 0.6.5 save your changes before choosing **Restart** in a debug session. The new process uses the same project and breakpoints. Its local variables start fresh. **Stop** during restart cancels the pending launch.

For a custom launcher, try `jaba editor --inspect neovim /absolute/path/to/nvim`. This checks that the path is executable without launching the editor. If Pashto appears as empty boxes, choose a font with Pashto coverage. For Emacs run **M-x load-file** on the installed jaba-mode.el and **M-x eglot** in a trusted project. For Sublime Text restart the editor to load the syntax. Its LSP example stays separate from your settings.

Already have a Helix or Sublime profile? Close the editor and use the optional profile helper in the source or private adapter bundle. Run `python3 editors/profile_settings.py helix connect SETTINGS` with the absolute path to your existing languages.toml. Review the local diff, which may include private settings. Add `--apply` to back up the original file and apply the edit. Use `disconnect` in place of `connect` to preview restoration. For Sublime use `sublime` and LSP.sublime-settings in strict JSON. The helper leaves personal edits in place if settings changed after setup.

### Optional desktop manager

<p dir="rtl" lang="ps">د خپل پروګرام دپاره نوی فولډر غوره کړئ. د بل چا پروګرام يوازې هله وچلوئ چې باور پرې لرئ.</p>

If you have a private standalone desktop build, keep the kit folder beside the manager. Open **JabaManager** inside its folder on Windows or Linux, or **JabaManager.app** on macOS. This bundle includes Python and Tk. You still need the host build tools for native programs.

1. Choose **Build check** to test compilation. Use **New project** and choose a new writable folder outside the kit.
2. Choose **Add viewer** to review the optional file registration. Open src/main.jaba using **Open With**. Review the source before choosing **Check** or **Run**. Only approve actions in projects you trust. Look for **سلام دنيا**.
3. Press Escape to stop a long check or run. A confirmed settings update finishes before the next action. Choose **Remove viewer** before moving the manager folder. Your chosen editor remains your own.

From a trusted staged kit folder without the standalone launcher, run `python3 scripts/jaba_manager.py` with Python 3.11+ and Tk. Use `py -3` on Windows. Ubuntu users can install the optional `python3-tk` package. Try the build check or choose a new project folder. The top panel checks the kit that launched the window. The private store below selects copies for the manager's run command. No network or administrator privileges are needed.

### Take a lesson offline

A prepared classroom folder contains START.html, COMPONENTS.json, a native kit, adapters, browser practice and a workbook. Ask the administrator to check the transferred classroom manifest against the independent digest before use. Leave the original read-only and save your files in your own home folder.

If your browser blocks local HTML files, run `python3 -m http.server 8765 --bind 127.0.0.1 --directory practice` from the verified folder. Use `py -3` on Windows. Open `http://127.0.0.1:8765/course/` on this machine. Stop the server with Ctrl+C. Keep personal files out of the served folder.

## Verify a development kit

Use a trusted checkout with a clean release build, a strict offline guide and Python 3.11 or newer. The kit ID contains the development milestone, source revision prefix, operating system and architecture. The compiler and language server still identify their compatibility version as 0.6.0. A kit ID does not announce a release.

```sh
python3 scripts/notices.py dist/kit-notices
python3 scripts/kit.py stage dist/kit --revision "$(git rev-parse HEAD)" --build target/release --notices dist/kit-notices
python3 scripts/kit.py verify dist/kit
python3 tests/kit.py dist/kit
```

Use a new destination for each stage. Keep the printed SHA-256 digest separately. Pass it to `verify` with `--sha256` to check the manifest against the original. The manifest covers the binaries, dictionary, editor data, standard library catalogue, guide, sample projects and notices. Checksums detect changed files. They do not authenticate an unknown distributor.

Run `python3 scripts/editor_doctor.py --native` to check the compiler found on PATH. Use `--compiler` with a trusted absolute path to choose another installation. The default probe checks the version and editor protocol. The native probe also links a generated greeting in an empty temporary directory. Neither probe executes the project. The JSON hides local paths unless you add `--show-paths`.

### Ubuntu development packages

On a clean Ubuntu 24.04 x86-64 build host with GNU tar, dpkg, clang-18, build-essential and Python 3.11+, stage the kit above. Set `KIT_SHA` to the manifest digest printed during staging. Use a new output directory.

```sh
python3 scripts/ubuntu_package.py dist/kit dist/ubuntu --sha256 "$KIT_SHA"
python3 tests/ubuntu_package.py dist/kit
cd dist/ubuntu
sha256sum --check SHA256SUMS
```

The test runs a native greeting from both formats and purges the Debian package in a disposable dpkg root. It uses the host dependency inventory and toolchain. It does not test dependency installation on a bare OS.

Choose one format on a test machine with the same prerequisites. For the archive, unpack with `tar -xzf jaba-*.tar.gz` in an empty directory containing just the selected archive. For the Debian package, run `sudo apt install ./jaba-dev-kit_*.deb` from the verified output directory. Use only one development Debian package at a time. Revision hashes do not encode upgrade order.

The development Debian package adds a command in `/usr/bin`. Verify it with `jaba halat --native`. The command belongs to one system package at a time. If apt proposes removing a kit you want to keep, cancel and use a portable copy. For the archive, use `./bin/jaba` in the extracted directory or put its `bin` directory on PATH in the current shell. Keep projects outside the kit. Remove only the extracted folder or uninstall the system package with `sudo apt purge jaba-dev-kit`.

### Windows and macOS development packages

Build each unsigned candidate on the intended host using the desktop source prerequisites above, Python 3.11+, a strict offline guide and a freshly staged kit. On Windows add Inno Setup 6 with ISCC on PATH. On macOS use the native developer tools with pkgbuild and lipo. From the checkout run the following with the original manifest digest in place of DIGEST.

```text
python scripts/desktop_package.py dist/kit dist/desktop --sha256 DIGEST
```

Use your Python 3 interpreter. Compare the file digest against the build record using Get-FileHash on Windows or shasum -a 256 on macOS. Use only your own trusted local builds. The packages are unsigned and these steps do not establish trust in downloads.

- Windows x64. Choose current user or administrator setup. The installer registers its `kit\bin` directory. Open a new terminal and check `jaba halat --native`. If the SDK is missing, install Visual Studio C++ tools, Windows SDK and Clang, then try an x64 developer shell. For a portable ZIP use `.\bin\jaba.exe` from the extracted folder. Use the setup uninstaller or delete only your portable copy after saving personal work.
- Intel or Apple Silicon macOS. Use Installer with administrator access to place the package under `/opt/jaba-0.9.0-dev.<revision>-macos-<architecture>`. Start a new login shell. To remove it, verify the installation inventory and receipt and save any personal files. The administrator should remove only this kit and its matching entry under `/etc/paths.d`, then forget the receipt with `sudo pkgutil --forget io.github.hassanraza-ai.jaba.dev.<revision>`. Use the first twelve characters of the source SHA. Forgetting a receipt alone leaves files installed.

Keep personal projects outside the kit. These disposable installer checks cover local development builds. For versioned public packages see the [beta installation guide](beta.md).

### Keep several development kits offline

Use Python 3.11+ from the checkout. Keep your existing compiler and personal projects outside the private store (default `~/.jaba-kits`). Use `--store PATH` before the command to choose another private local directory. Start with a staged or unpacked kit built for your host and a manifest digest from a trusted build record. Replace the uppercase placeholders below.

```text
python3 scripts/kit_manager.py install FIRST_KIT --sha256 FIRST_MANIFEST_SHA
python3 scripts/kit_manager.py current
python3 scripts/kit_manager.py run -- --version
python3 scripts/kit_manager.py update SECOND_KIT --sha256 SECOND_MANIFEST_SHA
python3 scripts/kit_manager.py list
python3 scripts/kit_manager.py rollback
python3 scripts/kit_manager.py select FIRST_ID
python3 scripts/kit_manager.py uninstall SECOND_ID
```

Run the absolute compiler path printed by `current`, or set that path in your editor. Selection does not rewrite PATH, editor settings or project files. The first install selects its kit. Later installs add a version without changing the selection. Update adds and selects the new kit. Rollback swaps the latest two selections. To uninstall the selected kit when others remain, select another first. The manager refuses to remove a kit containing extra files or changed contents.

Use `--preview` before an install, repair, update, select, rollback or uninstall operation to see its target without changing your selection. For a missing file, use `python3 scripts/kit_manager.py --preview repair FIRST_KIT --sha256 FIRST_MANIFEST_SHA`. Check the missing items and repeat without `--preview` to restore them. Modified or additional files are preserved and cause the repair to stop.

The manager verifies a private copy before replacing the selection file. After a failed update, check `current` and retry with the same trusted source and digest. A completed but unselected copy can be reused. A hard stop may leave temporary files. Check them before removing them manually. Do not edit the store while a command is running.

For the original v0.6 archive, keep its runtime and executable together outside the store. Follow the v0.6 project-copy procedure above and switch back using the original absolute path. On Ubuntu 24.04, run `python3 tests/kit_manager.py dist/kit PATH_TO_ORIGINAL_ARCHIVE` for the offline rehearsal. The old archive has no development manifest and is never imported as a new kit.

### Start a project from a development template

The development compiler embeds five offline starters. Run these commands from a writable folder.

```sh
jaba naway gradebook --template school
cd gradebook
jaba taza_ka --offline
jaba wazmoya --offline --locked
jaba wachalawa --offline --locked
```

The small school example imports a score helper and prints 18 and 20. See the separate roster example for attendance and reports. The default `minimal` starter prints a greeting. Choose `test` for a greeting with an expected-output fixture. For a local library, run `jaba naway numbers --template library` inside another project, then `jaba shamil_ka numbers --path numbers`. Import it with `راوړه numbers` and print `numbers.value()` to see 42.

For a one-request loopback service, create a project with `--template service`. From its directory run `jaba wachalawa -- 127.0.0.1:8050`. Within ten seconds of startup request `http://127.0.0.1:8050/hello` from a second terminal. Expect the JSON array `[1]`. Use an unused local port.

Both `نوی` and `naway` accept the same option. Use a new project name each time. The compiler refuses to overwrite an existing directory.

### Inspect records in development builds

In a single file, type a dot after a record value to request public fields. The server checks a temporary copy of a buffer up to 64 KiB. A partial name narrows the list. When a field is missing, J2024 suggests a matching public field only if the prefix is unique. Invalid surrounding code or unresolved imports can prevent these suggestions. The server does not run the program. Rename uses compiler-resolved sites and checks the edited copy before returning edits.

In the debugger, use `p name` at a stop or open the editor's variables view. A preview shows up to eight elements per container, four levels below the root, 48 values and 512 Unicode scalars before terminal escaping. Record fields appear in storage order. Nested text is quoted and limited to 64 scalars. An ellipsis indicates omitted content. The normal program output is unchanged.

## First session with an installed development kit

Try this offline in a new writable directory. Keep the kit intact. Follow the host prerequisites above and put its bin directory first on PATH. In VS Code or VSCodium set the user-level compiler path to that same executable.

1. Run `jaba walika salam.jaba`. Type `walika`, press Tab and add `("سلام")`. On the next line enter `:save` and confirm with `yes`. Run `jaba wachalawa salam.jaba` and look for `سلام`.
2. Replace the file with the two lines below and run `jaba wagora salam.jaba`. J1001 points to `نام`. Change it to `نوم`, check again, then run the file. Expect `مريم`.

```text
نوم = "مريم"
وليکه(نام)
```

3. Copy the kit's `examples/handoff` directory to a writable folder named `زما ښوونځے`. Open the copy, then run the commands below there. Use only the fictional pupil in this example.

```sh
jaba taza_ka --offline
jaba wazmoya --offline --locked
jaba jor kra --offline --locked --release -o register
jaba wachalawa --offline --locked
jaba palatana --offline --locked
```

The program prints `مريم` and `18` on separate lines. At the debugger prompt enter `b راپور.jaba:8`, then `c`. Inspect the pupil with `p کس`. Check the name and the mark in the record. Enter `s` to step and `c` to finish. In an editor open the copied project and set the same breakpoint in the report module. Inspect Locals when stopped. Keep the original sample for comparison.

### Select and repeat project tests

From a project with a lock, run `jaba wazmoya --locked --offline --filter score --repeat 3 --bench --release`. The filter is a case-sensitive substring of the file path relative to `tests`, with forward slashes. Use a Pashto filename or quote paths with spaces. Without a filter all tests run in sorted order.

Each selected source compiles once. Each repetition runs in a fresh process in the same project directory. Files written by a test can persist between runs. Expect between 1 and 100 runs per test, with at most 4096 runs in a command. A failing test stops its own repetitions and the runner moves to the next test. A mismatch or compilation diagnostic yields status 1. Bad arguments, no matches and setup errors yield status 2.

The optional `--bench` reports elapsed nanoseconds for each successful process including startup, execution and output capture. Compilation is excluded. Compare identical inputs, host and build settings. Timings have no pass threshold.
