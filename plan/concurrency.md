# Concurrency

[Plan](../PLAN.md) · [Functions](functions.md) · [Ownership](ownership.md)

## Approved vocabulary

| Concept | Pashto | Roman input |
| --- | --- | --- |
| Lock | `تالا` | `Tala` |
| Async | `بې_انتظاره` | `Be_intizara` |

## Approved architecture

- Use lightweight tasks and schedule runnable work automatically across CPU cores.
- Organize child tasks under a parent scope so their lifetimes are explicit.
- Use channels to pass messages between tasks.
- Support async/await so a waiting task can yield to other work.
- Extend [ownership and borrowing](ownership.md) checks to reject data races in safe code at compile time.

## Automatic lock release · agreed

A lock acquired for a protected scope is released automatically when control leaves that scope, including an early return. The programmer can return from inside the block without writing a separate unlock command. Suspending at an await point does not itself exit the scope.

### Planned checks

1. A task updates a shared counter and leaves the block normally. A second task can acquire the same lock.
2. A task finds an invalid input and returns early from inside the block. A second task can still acquire the lock.
3. Two tasks attempt unsynchronized writes to the same memory in safe code. The compiler should identify the conflicting accesses.

## Later release contract

Cancel child tasks cooperatively, wait for them before leaving the parent scope and run cleanup on cancellation. Reject suspension while holding a synchronous lock. Use `تالا_کړه` to acquire a scoped guard. Reserve `خلاص_کړه` for explicit early release, consuming the guard. Concurrency follows the single-threaded ownership tests.
