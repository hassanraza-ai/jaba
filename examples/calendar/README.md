# Calendar report names

Run `jaba wachalawa --offline` in this directory with the matching development build or paste the source into browser practice. Compare with [expected.txt](expected.txt).

The day after 28 February 2024 and the day before 1 March fall on the same leap day. Build a file name using ASCII digits, preserving the Pashto label. The component lookup makes the displayed result independent of the host path separator. The example also handles an invalid leap day in 1900 and a rejected path. It performs no file or clock access.

The date uses Gregorian rules. The year, month and day can each use a different digit family. Strict numeric parsing still rejects a mixed family inside a field. The final line explicitly converts display digits while retaining the marks on the name.
