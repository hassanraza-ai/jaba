# Data, systems and connectivity

[Library index](stdlib.md) · [Concurrency](concurrency.md) · [Errors](errors.md)

**Proposed scope.** These are design areas, not a final list of import paths. Each row includes a behavior to check before release.

## Local applications

| Area | Capabilities | Acceptance example |
| --- | --- | --- |
| Terminal | Standard input, output and error, prompts, pipes, redirected streams and exit status | A piped empty line remains distinguishable from end of input. |
| فايل | Read, write, append, metadata, directory traversal, temporary files and watching for changes | A missing file produces a recoverable error including its path. |
| Paths | Join, split, normalize, list extensions and locate project directories | Round-trip a folder name with spaces and Pashto letters. |
| نظام | Environment, command arguments, platform details, processes, signals and timeouts | Pass a filename containing spaces as one argument. |
| Configuration | Parse TOML, read project settings and validate required fields | Point to the offending line in a malformed `jaba.toml`. |
| CLI options | Parse flags, subcommands, positional arguments and generate help | Explain an unknown flag in Pashto and suggest an existing spelling. |

## Formats and storage

| Area | Capabilities | Acceptance example |
| --- | --- | --- |
| JSON | Typed and dynamic decoding, encoding, formatting and streaming | Report the path of a field with an unexpected type. |
| CSV and TSV | Quoting, headers, row iteration, custom delimiters and writing | Round-trip an embedded newline and quoted comma. |
| Binary formats | Fixed-width numbers, byte order, hex and Base64 | Reject truncated fields at a precise offset. |
| Compression and archives | Stream compression and decompression, archive listing and extraction limits | Stop a read when the caller's output limit is reached. |
| ډېټابېس and SQL | Local SQLite first, parameter binding, rows, transactions, rollback and connection cleanup | A failed import rolls back the batch. A successful query with no rows is distinct from failure. |
| Additional drivers | Common driver interface, pooling and migrations | State which database-specific features require an optional package. |

## Network and concurrent services

| Area | Capabilities | Acceptance example |
| --- | --- | --- |
| شبکه | Address parsing, name resolution, TCP and UDP sockets, timeouts and cancellation | A cancelled local connection releases its resources. |
| URLs | Parse and build URLs, encode query parameters and resolve relative paths | Round-trip a Pashto search term. |
| HTTP | Client and server, headers, streaming bodies, routing, redirects, HTTPS and request limits | Distinguish a response with status 404 from a connection failure. |
| WebSocket | Text and binary messages, close events and reconnect policy | A peer closing during a read yields an explicit status. |
| Tasks and channels | Spawn, await, cancellation, deadlines, bounded channels and completion | A full bounded channel applies backpressure. |
| Synchronization | Scoped locks, coordinated startup and task-safe queues | An early return releases the lock as agreed in the concurrency plan. |

## End-to-end review

Load a UTF-8 CSV classroom register into a temporary database. Query it by name and return JSON through a local HTTP endpoint. Compare the response with the original Pashto spelling. Repeat with an invalid row and verify that the database remains unchanged. Use local fixtures so the check can run offline.
