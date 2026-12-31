# د پروګرام ليکلو مشقونه · Jaba workbook

[Browser milestone](../plan/v0.11.md) · [School exercise](../plan/school-application.md) · [Lesson sources](lessons.py)

The workbook is in Pakistani Pashto. It starts with a single misspelling and ends with a local database and a one-request HTTP application. Each lesson asks for a prediction, gives a starter containing one intentional mistake, shows the target output, and offers a hint, worked solution and further experiment. The ZIP files contain only source, a practice manifest, stdin and any lesson data. No account, package download or editor extension is needed to work through the built course locally.

## Open a local build

Prepare the locked browser dependencies as in [browser CI](../.github/workflows/playground.yml). From the repository root run the following commands, then visit [the local workbook](http://127.0.0.1:8000/course/). The static server binds only to loopback. Stop it with Ctrl+C. Generated files stay under `dist/playground/course/`. Building does not update GitHub Pages.

```sh
scripts/playground.sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist/playground
```

Select the starter ZIP in the workbook. In practice, open Projects, choose the ZIP, check the preview and save a new project. Use Run. Some starters produce a wrong answer and three fail checking. Try a repair before expanding the hint or solution. The first eleven lessons also run with the native development kit. Extract each ZIP into an empty directory, inspect it and run `jaba wachalawa --offline` from `practice`. Use a fresh folder per project.

| Lessons | Focus |
| --- | --- |
| 1–3 | Greeting, Roman input, two marks and an inclusive comparison |
| 4–7 | Lists, zero-based positions, filtering, reusable operations, a one-pass maximum over a nonempty list of marks |
| 8–9 | Transfer versus copying, parsing and checked errors |
| 10 · S7 | Read a virtual file, repair a diagnostic, edit data, save and reopen a project, then compare a native run |
| 11 | Use a separate module and check the ordinary and upper-bound cases |
| 12 | Native SQLite on a disposable local file, with a parameterized query and repeatable writes |
| 13 | Native HTTP on loopback with a second terminal for `curl`, one request and a ten-second deadline |

The provider lessons use Linux shell syntax, SQLite in the native runtime and a free local TCP port. Never enter real records. The HTTP example is unauthenticated. Keep the address on loopback and stop the process if you change your mind. The server runs only when explicitly started. The browser can display these sources but cannot operate a real database or host a listener.

## Rehearse S7

1. Import `register-start.zip`. Run it and follow J1001 to `وليکه(ټوله)`. The running total was declared as `ټول`. Repair the argument and run again. The two marks ۰ and ۸۰ add to 80.
2. Append ۲۰ on a new line in `نمرې.txt` and run again. Verify 100. Download the project using the native export dialog. Re-import with a different project name and reload. The report should still be 100.
3. Extract the export into a fresh directory and run the same source natively. Keep the data file next to `jaba.toml`. The reported total should match the browser. A misspelled file path instead exercises the file error branch.

## Repeat the tests

Run the [browser exercise](../tests/course_browser.py) with Playwright and Chromium, then the [native checks](../tests/course_native.py) on Linux. Choose an unused export filename. Only the workbook's own known exercise archives belong in these tests. The native test compiles and runs code from the generated files.

```sh
python3 tests/course_browser.py dist/s7.zip
python3 tests/course_native.py target/release/jaba
python3 tests/course_native.py target/release/jaba dist/s7.zip
```

`python3 scripts/course.py` rebuilds only the workbook. [The generator](../scripts/course.py) uses fixed ZIP metadata. The manifest must match the existing project importer. Recheck the workbook after any format change. Scripted browser checks do not establish participant acceptance.
