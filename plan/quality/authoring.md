# Q3 · Pakistani Pashto authoring and diagnostics

[Quality index](README.md) · [Vocabulary](../keywords.md) · [Editor evidence](../editor-experience.md) · [Study](../editor-study.md)

Use the terminal as the baseline. Follow one lesson across plain UTF-8 files, editor adapters and web practice. Preserve Latin identifiers and quoted text. Convert only explicit Roman input. Check exact logical order separately from displayed direction.

- [x] Exercise a greeting and a useful calculation from Roman input and saved Pashto. Compare command aliases, formatting twice, source bytes, success and failed check behavior. Include mixed digits, combining marks and a path with spaces.
- [x] Rehearse deliberate mistakes in beginner and machine modes. Require the right source, line, code and an actionable repair in Pashto. Fix a concrete gap. Apply each correction in a disposable copy, check again and compare output. Preserve J1001 and generic suggestion limits.
- [x] Check the vocabulary tables, terminal, LSP diagnostics, completion and the browser course. Retain offline export, interrupted update and two-tab draft recovery. Report differences by interface.
- [ ] When authorized, verify terminology with Pakistani Pashto speakers and assess physical keyboards, IMEs, screen readers, touch and small screens. Keep the existing five-person study and five-minute target pending. No simulated result counts.

Classify unclear wording, hidden focus, incorrect bidi ordering and a wrong suggestion independently. Keep an exact before and after program and never apply a speculative rewrite to user files.

### Values in beginner messages

At bae6c15, checking `وليکه(۲.5)` with `--diagnostics=beginner` showed 18 or ۱۸ and a conditional greeting. The scanner now retains the actual digits and decimal point in both spellings. For this input it offers `2.5` or `۲.۵`. A hint describes the whole literal while the primary diagnostic still locates a mismatched digit. Long literals receive bounded general advice. The compiler never rewrites the learner's file. J2003 explains a type difference instead of always showing a list. J2030 now explains missing branches without showing an unrelated result match.

The [CLI regression](../../tests/cli.py) on Ubuntu 24.04 passed the Roman greeting and score workflow, both command spellings, combining marks, preserved failed inputs, machine byte spans, six numeric repairs and repeat formatting. The first long-literal expectation missed the J0012 summary after 20 J0006 diagnostics. The corrected test checks both. All 11 [existing repair fixtures](../../tests/diagnostics.json), 161 input rows, 144 LSP events and the numbered contract check passed. The 17 linked suites were referenced by that check. Formatting, strict Clippy and 67 workspace tests passed. Browser and real-device limits remain as listed above. Wording awaits speaker review.

### Browser rehearsal

The da1f3c1 compiler and browser sources were unchanged when the [local bundle](../../scripts/playground.sh) was rebuilt with Rust 1.88.0. [Practice](../../tests/practice.mjs) passed 100 native fixture comparisons, eight ownership rejections, eleven diagnostic repairs and 240 constant/runtime pairs plus nine faults. A direct [WebAssembly call](../../tests/wasm-run.mjs) for `وليکه(۲.5)` returned J0006 with `2.5 يا ۲.۵`. It also produced the exact [shop transcript](../../examples/shop/expected.txt) from the sample day.

[Browser CI](https://github.com/hassanraza-ai/jaba/actions/runs/53064161090) passed Chromium 158.0.8127.88, Firefox 142.0.1 and WebKit 26.0, including the Pixel 5 and iPhone 13 emulation profiles. Offline tests covered an interrupted update, an older UI, a busy second tab, recovery, ZIP and clear. [System Safari](https://github.com/hassanraza-ai/jaba/actions/runs/53064186619) passed separately. These are automated checks only.
