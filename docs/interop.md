# Calling across languages

A teacher has three scores, 12, 15 and 12. The examples in `examples/bridge` use the same arithmetic mean, 13, in Jaba, C and Rust. These instructions target the Linux x86-64 development build with Clang 18 and Rust 1.88.

## Call Jaba from C or Rust

From the source or installed package directory, choose an unused destination.

```sh
jaba jor kra examples/bridge/api.jaba --library --release -o classroom
cat classroom/jaba.json
clang-18 -std=c17 -Iclassroom examples/bridge/caller.c -Lclassroom -ljaba -Wl,-rpath,"$PWD/classroom" -o caller
./caller
JABA_LIB="$PWD/classroom" rustc --edition=2024 examples/bridge/caller.rs -L native=classroom -o rust-caller
LD_LIBRARY_PATH="$PWD/classroom" ./rust-caller
```

Both programs exit silently when all their assertions pass. Use `ښکاره کار_وکړه` to export a function from the entry file. The generated `jaba.json` maps each source name to a numbered symbol. Regenerate clients with the library whenever function order changes. Import declarations from `jaba.h` or `bindings.rs`. Keep `libjaba.so` next to the mapping. Loading the library does not execute top-level statements.

## Call C or Rust from Jaba

Create a project with `jaba naway school`. In the parent directory, build **one** trusted adapter. The C version needs the header from the previous step.

```sh
clang-18 -std=c17 -fPIC -shared -Iclassroom examples/bridge/adapter.c -o school/adapter.so
```

For the Rust version, use this command instead.

```sh
rustc --edition=2024 --crate-type=cdylib examples/bridge/adapter.rs -o school/adapter.so
```

Append the declaration to `school/jaba.toml`. Use a quoted Pashto alias and the actual foreign symbol.

```toml
[foreign."اوسط"]
library = "adapter.so"
symbol = "class_mean"
params = ["ints"]
result = "decimal"
```

Replace `school/src/main.jaba` with the following program.

```text
وګوره اوسط([12، 15، 12])
    کامياب(v)
        وليکه(v)
    غلطي(e)
        وليکه(e)
```

Run `cd school` and `jaba wachalawa`. Expect `13.0`. Change the list to `[]` and expect a checked failure containing the file position, alias, symbol and library path. Both sample adapters truncate fractional millionths. The C example accepts classroom marks from 0 through 100. The Rust adapter contains arithmetic panics inside its boundary.

Only declare reviewed native code. It runs with the program's permissions. Checking and compiling leave the adapter unloaded. The compiler resolves the library path relative to the project directory and records its absolute location. Rebuild after moving the project.

## Version 1 value contract

| Manifest | Tag | Representation |
| --- | --- | --- |
| int | 1 | Signed 64-bit integer |
| bool | 2 | Zero or one |
| text | 4 | UTF-8 with a byte count, including any embedded zeros |
| ints | 5 | Signed 64-bit elements with an element count |
| decimal | 8 | Signed 64-bit count of millionths |

A native caller can also supply raw bytes (tag 9) for an integer list. Tag 0 means no return value. The mapping's wrapper field is 0 for an ordinary result, 1 for a checked result with a text error, or 2 for an option. A call returns status 0 for success, 1 for bad input, 2 for a type error, 3 for invalid UTF-8, 10 for a checked failure, 11 for absence or a 5000-series runtime fault.

The caller owns and borrows out the arguments for one synchronous call. Provide aligned, initialized memory for the declared range. Only zero-length buffers may use a null data pointer. Limit each buffer to 16 MiB. The recipient copies values. Always return the output slot to the producer's `jaba_v1_release` exactly once, including on failure. Never release inputs or retain returned pointers after release. Keep handles private to the adapter. Do not unwind, call back into Jaba or share slots between threads.
