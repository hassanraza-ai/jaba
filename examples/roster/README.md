# د زده کوونکو نوملړ · Class register

Use a compiler and runtime built together from the development branch. The project manifest uses the current development compiler identifier. The published v0.6.0 binary predates arrays of structures.

From the repository root on Ubuntu with Clang 18 and the build prerequisites installed, run

```sh
cargo build --workspace --release --locked
export PATH="$PWD/target/release:$PATH"
cd examples/roster
jaba wagora
jaba wachalawa
```

Compare the output with [expected.txt](expected.txt). All records are fictional. The first pupil earned zero. The second was absent. The fourth has no mark yet and shares a name with the first. The number identifies a pupil.

In [main.jaba](src/main.jaba), each student has one attendance value. The list holds typed records. The loop borrows each one and calls its display method. Try changing ۸۰ to ۹۰. For a deliberate type error, append `حالت.غيرحاضر` directly to the student list and inspect J2003. Wrap the status in a complete student record to fix it.
