# Jaba documentation on GitHub Pages

[Plan](../PLAN.md) · [Language](language.md) · [Toolchain](toolchain.md)

**Decision.** Host comprehensive, easy-to-understand Jaba documentation on GitHub Pages. A beginner should be able to write a first program without prior programming experience. An experienced developer should be able to look up a precise rule quickly.

## site navigation

| Section | What readers should find |
| --- | --- |
| Start here | Installation, keyboard setup, a first program, the exact build command and expected output |
| Learn Jaba | Short lessons on names, values, indentation, conditions, loops, functions, types, ownership and errors |
| Language reference | Grammar, every reserved word and alias, operator precedence, scope, borrowing rules and edge cases |
| [Standard library](stdlib.md) | Each public API's signature, inputs, return value, ownership behavior, possible errors and examples |
| Tools | Pashto commands, Roman input hints, editor setup, formatting, testing and project management |
| Troubleshooting | A [diagnostic guide](diagnostics.md) searchable by error code and Pashto wording, with a failing example, cause and corrected code |
| Cookbook | Complete small projects that combine topics, with links back to individual rules |

## Sample lesson · Choosing between two branches

1. Start with the [age example](keywords.md). Ask the reader to predict the result for 18.
2. Show how typing `gani` offers `ګنې`. Explain why it aligns with the condition.
3. Change 18 to 17 as the input age while keeping the threshold fixed. Show how the output changes from `هو` to `نه`.
4. Show the equivalent [Pashto comparison](comparisons.md). Ask which forms include someone who is exactly 18.
5. Have the reader move a statement outside the block and predict when it runs. Link to the indentation rule.

## Sample lesson · Setting a value and checking it

Walk through the [arithmetic examples](arithmetic.md). First assign the result of adding 10 and 5. Next compare the result with 15. Ask the learner which line changes the stored value and which produces a Boolean. Show both ways to write each line.

## quality checks

- Use everyday Pakistani Pashto, introduce one concept at a time and define new terms. Provide Roman input hints and a searchable English glossary.
- Offer search by Pashto spelling and Roman typing hint. Test right-to-left paragraphs, mixed-direction code, keyboard navigation and narrow screens.
- Preserve indentation and source character order when copying code. Separate commands from output.
- Once a compiler exists, run examples against the documented release and check output and internal links before publishing. Mark draft features clearly.
- Ask a first-time reader to finish a lesson unaided and an experienced reader to find all six Boolean spellings.

## Publication

Keep Markdown under `docs/` during development. Use a pinned MkDocs build with local styles for right-to-left paragraphs, logical code order and copy buttons. Test the generated static site offline before GitHub Pages publication. Build previews on pull requests with read-only permissions. Publish only via a separate authorized release action. The preview guide covers installation, input, first build, common failures and the supported API. Label future chapters by milestone.

## Development guide checks

The [read-only preview workflow](../.github/workflows/guide.yml) builds the nine-page guide and runs [browser tests](../tests/guide_browser.py). Chromium passed the packaged content at 360 and 1280 pixels. The harness disables network access and serves only files from the built site through Playwright. It checks page widths, right-to-left text, active navigation, searches for `WALIKA`, `وليکه` and `J1001`, keyboard navigation and the exact indentation and character order in a copied program. Both a simulated clipboard and manual selection are covered. The [compiler checks](../tests/guide.py) run all 15 lessons and inspect local links. These automated checks leave independent reader and speaker feedback open.

## Language assessment and guide refresh

- [x] Distinguish the public v0.6.0 compiler, native development builds and browser practice. Include a runnable puzzle, known limits, the design goals, subjective maturity estimates and release criteria in [About Jaba](../docs/status.md).
- [x] Verify the [performance guide](../docs/performance.md) and [README](../README.md) against the same 30-sample source data. Include tail latency, regressions and separate CPU placement experiments.
- [x] Verify the hosted guide, search and practice links. Retain the existing release archives, checksums and practice application.

The [source at d02483c](https://github.com/hassanraza-ai/jaba/commit/d02483c038c9a7dfabdb9319ee318f2ddb884bd6) passed [offline documentation](https://github.com/hassanraza-ai/jaba/actions/runs/53073691852) with 197 local references, 42 fragments and Chromium at 360 and 1280 pixels. [Linux conformance](https://github.com/hassanraza-ai/jaba/actions/runs/53073691796) passed 15 runnable lessons, 200 native executions and 110 memory checks. The verified public v0.6.0 compiler also ran all 15 guide programs locally.

[Pages deployment a1b1986](https://github.com/hassanraza-ai/jaba/actions/runs/53073713526) updated nine HTML pages, styles, scripts and offline search data. The live files matched the staged guide. Live Chromium checks opened the score, blank, greeting, marks and traffic lessons. The download and playground trees match ca43c25, including the byte-verified v0.6.0 archive and checksum. No compiler or package release was made. Independent review and participant testing remain open.
