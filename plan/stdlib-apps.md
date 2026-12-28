# Media, application tools and quality

[Library index](stdlib.md) · [Diagnostics](diagnostics.md) · [GitHub Pages guide](documentation.md)

**Proposed scope.** Introduce basic tests and logs with the core library. Evaluate heavier features independently so a small terminal program can stay small.

## Graphics and audio

| Area | Operations | Review case |
| --- | --- | --- |
| انځور | Pixels, colors, lines, shapes, transforms, cropping, resizing and image encoding | Render a chart to PNG without opening a window. |
| Text rendering | Font fallback, shaping, right-to-left layout, wrapping and measurement | Show connected Pashto letters, numbers and a Latin legend together. |
| Charts | Bar and line charts, axes, labels, legends and text summaries | Supply a table and a readable summary of the chart values. |
| Windows and events | Keyboard, pointer, resize, focus and timers | Keep keyboard navigation usable with right-to-left labels. |
| غږ | Audio buffers, file input and output, playback, recording and mixing | Process a silent buffer offline and report a missing device clearly. |
| Geometry | Points, rectangles, vectors, distances and intersections | Define behavior where rectangles touch at a boundary. |

## Developer tools

| Area | Operations | Review case |
| --- | --- | --- |
| ازموينه | Assertions, table-driven tests, fixtures, temporary directories and expected errors | An assertion shows source location, expected value and actual value. |
| Test utilities | Deterministic clocks, seeded generators, local test servers and property checks | Reproduce a failing generated input from its seed. |
| ریکارډ | Structured events, levels, timestamps, filtering and text or JSON output | A machine-readable log preserves a Pashto message as valid JSON. |
| Benchmarking | Repeated measurements, warmups, memory statistics and result export | Compare the same workload across two builds with compiler settings recorded. |
| Diagnostics | Stack traces, source locations, error chains and readable formatting | Trace a failed import back to the faulty CSV row. |

## Proposed public API checklist

For each function, document the Pashto name, Roman input hint, parameters, return type, ownership behavior, mutation, possible failures, portability and a working example with expected output. Flag operations that allocate, block, perform I/O or require optional components. For collections, give time and space costs.

Before publishing a release, run reference examples against that release, check failure cases and verify links from compiler diagnostics. Include at least one mixed-script example in every text-facing module. Keep the reference searchable by task, Pashto word and Roman input.

## Capstone

Build a small report from the classroom scores used in the [core walkthrough](stdlib-core.md). Export a chart with Pashto labels, include a text summary and test the values without a display or audio device. The command-line report should remain usable when graphical support is unavailable.
