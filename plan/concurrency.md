# Concurrency

[Plan](../PLAN.md) · [Functions](functions.md) · [Ownership](ownership.md)

## Approved vocabulary

| Concept | Pashto | Roman input |
| --- | --- | --- |
| Lock | `تالا` | `Tala` |
| Async | `بې_انتظاره` | `Be_intizara` |

## Still under discussion

The proposed design combines lightweight tasks, channels, structured concurrency, automatic scheduling across cores, async/await and compile-time checks against data races in safe code.

The words for acquiring and releasing a lock remain open. The candidates are `تالا_کړه` and `خلاص_کړه`. Decide whether leaving the protected scope should release the lock automatically, including on early return.
