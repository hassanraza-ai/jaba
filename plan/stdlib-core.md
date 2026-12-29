# Core library and Pakistani Pashto text

[Library index](stdlib.md) · [Input](input.md) · [Type names](types.md)

**Proposed scope.** Names marked with an asterisk are candidates for speaker review. English labels describe capabilities awaiting a Pashto name.

## Text and numbers

| Area | Public operations to design | First review case |
| --- | --- | --- |
| ليک | Split, join, trim, compare, search, replace, format and iterate by grapheme | Preserve the marks on a letter when slicing. |
| UTF8 | Validate, encode, decode and report malformed byte offsets | Decode a character split across two input buffers. |
| Pashto locale | Format Pakistani numbers and dates, compare names, support right-to-left labels | Display a Pashto name beside a Latin filename without changing either string. |
| Numeric conversion | Parse signed integers and decimals with explicit digit and separator policies | Parse `۱۲۳`, `١٢٣` and `123` as 123. Reject trailing text with a location. |
| Pattern matching in text | Exact, prefix, suffix and regular-expression search with captures | A failed match returns absence. A malformed pattern returns an error. |
| حساب | Absolute value, rounding, roots, powers, logarithms, trigonometry and constants | Document domain errors and rounding at half values. |
| احصايه* | Mean, median, percentiles, variance, frequency tables and running totals | Make the empty sample and single-value cases explicit. |
| Precision | Checked arithmetic, large integers, exact decimals and conversions | Explain how to round a decimal amount without silently losing precision. |
| تصادفي | Seeded sequences, sample, shuffle and bounded draws | Reproduce a classroom simulation using a fixed seed and generator version. |
| وخت | Calendar dates, durations, time zones, parsing, formatting and monotonic elapsed time | Reject invalid dates and distinguish elapsed time from wall time. |

### Text rules to test with speakers

Keep the stored spelling intact. Offer explicit normalization for searching. Preserve distinctions between Pashto letters such as `ی`, `ي`, `ې`, `ۍ` and `ئ`. Treat the byte count, Unicode scalar count and user-perceived length as different operations. For example, the letter `ب` followed by a combining vowel mark forms a single grapheme with two scalar values. Document the cost of counting graphemes.

## Collections and reusable algorithms

| Area | Public operations to design | Edge case |
| --- | --- | --- |
| لړۍ | Index, slice, append, insert, remove, reserve and iterate | A borrowed slice must remain valid while in use. |
| قاموس* | Key lookup, insertion, update, removal and iteration | Distinguish a missing key from a stored zero. |
| Sets | Membership, union, intersection and difference | Duplicates must not increase size. |
| Queues and stacks | First-in and last-in removal, bounded queues and priority queues | An empty removal yields absence. |
| Iterators | Map, filter, enumerate, zip, fold, flatten, take and group | Taking three items from a long stream should read only what is needed. |
| Algorithms | Stable sorting, binary search, partition and custom comparators | Document sorted-input requirements and tie handling. |
| Buffers | Byte arrays, views, readers, writers and buffered copies | Handle partial writes and propagate errors. |

## Classroom walkthrough

Read names and scores one line at a time. Parse local or Western digits, report an invalid score with its line number and keep valid rows. Calculate the class total and median, then sort equal scores in input order. Test an empty class, repeated names, a missing score and a final line without a newline. Display the original spellings in the report.

## Development evidence

The [standard catalog](../crates/catalog/src/lib.rs) supplies module names, Roman hints, types and result shapes. The [standard tests](../tests/standard.py) and [container tests](../tests/containers.py) check the native implementations. The [classroom report](../examples/report.jaba) combines the built-ins. The [reference](../docs/reference.md) documents copying, bounds, iteration and the current type restrictions. These first operations use integer arrays and text keys. Persistent container operations return new values. Slices copy their result. General lazy streams, arbitrary container element types and zero-copy views are further extensions.
