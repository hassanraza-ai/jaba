# Offline test lab

Use a matching development compiler. Work in a copy with no external dependencies. All names and marks are fictional.

```sh
jaba taza_ka --offline
jaba wachalawa --offline --locked
jaba wazmoya --offline --locked
jaba wazmoya --offline --locked --filter mock --repeat 3 --bench --release
```

The application totals 6 and 12. The mock supplies 0 and 20 through the same function parameter. Change the expected 20 in the copied mock test to 19 to see the Pashto assertion and a failing status. Restore 20 before rerunning.

The clock test freezes and advances a thread-local clock, then restores it. The file test creates a temporary directory, saves mixed digits and a four-byte character, reads the character by byte offset and explicitly closes the directory on success or checked failure. Use only disposable data. Process timing includes startup and output capture.

These are native project checks. Browser practice supports the basic assertions, without exposing the test runner, host files or test clock. No new dependency is required.
