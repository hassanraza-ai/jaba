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

## Try a session

After the four initial rows, enter one command per line. Type `مرسته` for help. Use a comma or `،` between fields. Names may contain spaces but cannot contain a separator. End with `بس` or EOF. This development example keeps edits in memory for the current session only.

| Example | Effect |
| --- | --- |
| `داخل،۵،مريم` | Enrol pupil 5 without a mark. The name can repeat. |
| `نمرې،۵،۱۰۰` | Record a mark from 0 through 100. |
| `لټون،۵` | Look up pupil 5 by number. |
| `غيرحاضر،۵` | Replace the previous status with absence. |
| `بې_نمرې،۵` | Clear the mark without marking the pupil absent. |
| `نوملړ` | List all pupils in enrolment order. |
| `راپور` | Count graded, absent and ungraded pupils. Average graded marks only, rounded to two decimal places. |
| `ترتيب` | List graded pupils by ascending mark. Ties keep enrolment order. |
| `لوړې` | Show graded marks of 80 or more in the same order. |
| `لوړې،۹۰` | Set a minimum mark for this report. Use any integer from 0 through 100. The saved marks stay unchanged. |
| `ټيټې` | Show marks below 80, including zero. Both filters skip absences and ungraded pupils. |

Try `نمرې،۵،۱۰۱` and then `لټون،۵`. An invalid correction leaves the last valid record intact. A class without graded pupils reports `اوسط — نشته`.

To replay [the test session](commands.txt) in the project directory run

```sh
jaba wachalawa < commands.txt > actual.txt
diff -u session.txt actual.txt
```

The same command file and [expected output](session.txt) run against both native modes and the browser engine. The packaged v0.6 compiler and previously deployed website are versioned separately.
