# د ژبې اصول · Reference

Use this page to look up a rule. For a first program, try the [classroom score](learn.md#make-a-decision). Sections marked **Development** describe features on `main`. [Check your edition](status.md#which-jaba-am-i-using) before using them. Host libraries and hardware can impose additional requirements.

## Files and names

Use one UTF-8 `.jaba` file up to 4 MiB. Indent each block by four spaces. Inside brackets or parentheses you can continue on the next line. End statements with a newline. `#` starts a comment outside quotes. `##` above a declaration documents it. Accept LF or CRLF.

Names use Unicode 16 identifier letters or underscore, with digits allowed after the start. Lookup uses NFC and distinguishes case. Latin and Pashto names both work. Invisible direction controls in code produce an error. Positions count from one in logical order.

## Values

| Type | Example | Rule |
| --- | --- | --- |
| `پوره شمېره` | `-18` | signed 64-bit integer |
| `ليک` | `"سلام"` | immutable UTF-8 text |
| `حرف` | `'پ'` | one Unicode scalar |
| `هو_نه` | `سم` | true words `سم`, `صحيح`, `رښتيا` and false words `ناسم`, `غلط`, `دروغ` |
| `لړۍ[پوره شمېره]` | `[1، 2]` | one-dimensional array of matching scalars, first index zero |
| `تش` | bare return | unit result |

Use `x: پوره شمېره = 5` to specify a type. Give an empty array an element type if context leaves it unclear. A text template can include `{name}`. Use `{{` or `}}` to display one brace. Escape a quote or backslash with a backslash. Use `\n` and `\t` for newline and tab.

## Statements and reserved words

- `که ... نو` begins a condition. Add `ګنې که ... نو` or `ګنې` at the same indentation. Each condition needs a Boolean.
- `تر څو condition` repeats while true. `د هر x په items کښې` visits items in order. `د 1 نه تر 10 پورې` repeats ten times. The range includes both ends and skips descending bounds. Use `ودرېږه` to break or `دوام ورکړه` to continue.
- `کار_وکړه` introduces a function. `ښکاره` and `پټ` mark visibility. Functions are private by default. Use `واپس ورکړه` for early return or use a direct final expression. Pass arguments in order followed by any named arguments. Omitted defaults are evaluated in parameter order. A recursive function needs parameter and return annotations.
- Write statements at the top level or define a parameterless `شروع()`. A file containing only constants and functions without an entry point can be checked.
- `=` and `برابر کړه` assign. Bindings are immutable by default. Mark a changing name `بدلېدونکی`. Use `ټاکلے` for a compile-time scalar constant. Inside a block a marked or annotated name can shadow an outer one.
- Reading text or an array as a function argument borrows it. Assigning an owned value to a new name transfers ownership. An old owner cannot be used again unless reinitialized. Borrowed text and array parameters cannot escape. Integers, Booleans and characters copy.

The six Boolean words and `که نو ګنې او يا نه بدلېدونکی ټاکلے کار_وکړه ښکاره پټ واپس ودرېږه دوام د تر منفي` are reserved. Other words in phrases depend on context. Built-ins can be shadowed.

## Operators

From highest to lowest precedence, use calls and indexing, power (`**` or `طاقت`), unary minus (`-` or `منفي`), product (`* / %` or `ضرب تقسيم باقي`), sum (`+ -` or `جمع منفي`), comparison, negation (`نه`), AND (`او`), OR (`يا`). Power groups to the right. AND and OR skip unnecessary work. Use parentheses to group expressions. Arithmetic checks overflow. Division truncates toward zero, remainder follows the dividend and power requires a nonnegative exponent.

| Symbol | Condition | Meaning |
| --- | --- | --- |
| `>` | `عمر د 18 نه زيات دے` | over 18 |
| `<` | `عمر د 18 نه کم دے` | under 18 |
| `>=` | `عمر 18 يا زيات دے` | at least 18 |
| `<=` | `عمر 18 يا کم دے` | at most 18 |
| `==` | `عمر د 18 سره برابر دے` | equal |
| `!=` | `عمر د 18 سره برابر نه دے` | different |

Use two comparisons with `او` for a range. Inclusive word forms take a single name or numeral as the threshold.

## Built-in library

These four original functions borrow their inputs. Supply positional arguments. Use either `,` or `،` as a separator.

| Call | Result | Failure |
| --- | --- | --- |
| `وليکه(سم)` | Print one scalar and newline, return unit. Booleans print `سم` or `ناسم` | J5005 on output failure |
| `اوږدوالے("بَ")` | Integer 1. Counts graphemes for text or elements for an array | Type error for other inputs |
| `شمېر([1,2,1], 1)` | Integer 2. Counts exact matches | Element type must match |
| `مجموعه([1,2])` | Integer 3. Empty integer arrays sum to zero | J5001 on overflow |

## Compiler limits

The compiler targets Ubuntu 24.04 x86-64. Complex expressions and nesting have a depth limit of 256. Generated programs limit nested calls to 512 including the entry frame. See the [project guide](development.md) and [foreign calls](interop.md) for working examples.

## Structures and alternatives in v0.2

- `جوړ_کړه` (Jorka) declares a structure. Give each field a type. Fields default to private access. Prefix a field with `ښکاره` for direct reads. Construct with positional arguments followed by named arguments. Each field must be provided exactly once.
- A nested `کار_وکړه` declares a method. Its first parameter `خپل` (khpal) borrows the receiver. Call it with a dot and parentheses.
- `انتخاب` (Intikhab) declares alternatives. An arm can carry multiple typed fields. A constructor consumes text and other owned data. Use `وګوره` (Wagora) to borrow and unpack exactly one alternative. Cover every case. In v0.6 write each case once. Development builds also support guards as shown below. An arm may return explicitly.
- Use an annotation when the compiler cannot yet identify the type of a receiver. The current implementation has space for 112 distinct named types per compilation. The released v0.6 compiler accepts scalar array elements.

## Development preview · Arrays of named types

A development build from main also accepts `لړۍ[زده_کوونکی]` for a class of students. Declare the student structure first. A list can contain different alternatives of one enum. Mixing two different record types gives J2003 even if their fields look alike.

Use `د هر` to read the elements, `اوږدوالے` to get the length and `ورزيات_کړه` to append to a mutable list. Indexing starts at zero. An indexed student is borrowed. Use `نقل(کسان[0])` for an independent owner. Reverse is supported. To sort by marks, order the numeric keys and read the corresponding students by index.

For a matrix, write `ټولګي: لړۍ[لړۍ[پوره شمېره]] = [[۱۲، ۱۸]، []]`. Read the second mark of the first row with `ټولګي[0][1]`. Rows can differ in length. To edit a row separately, start with `بدلېدونکی قطار = نقل(ټولګي[0])`. The development compiler accepts up to four consecutive array levels.

## Development preview · Returning several values

When a function returns a name and a mark together, write the types in the same order as the values. Use parentheses and either comma spelling.

```text
کار_وکړه راپور() -> (ليک، پوره شمېره)
    ("حسن"، ۱۸)

جوړه = راپور()
وليکه(جوړه[۰])
(نوم، نمرې) = جوړه
وليکه(نمرې)
```

This prints `حسن` and then `18`. The first line of output reads position zero. A position must be a literal so the compiler knows the member type. The next statement consumes the tuple and gives each value a new name. Use `(نوم، نمرې) = نقل(جوړه)` to keep the original. A nested pattern like `(نوم، (نمرې، حاضر))` works too.

A tuple has two or more members. Their order and types matter. Parentheses around one expression still group it. Give an empty array member a type, for example `قطار: (ليک، لړۍ[پوره شمېره]) = ("حسن"، [])`. Each distinct tuple shape shares the compiler's 112-type limit with records, enums and outcomes.

## Development preview · Reusable containers

Give a field a type parameter when several structures would otherwise differ only in what they hold. Here `T` stands for the type of one item.

```text
جوړ_کړه ټولګے[T]
    ښکاره کسان: لړۍ[T]

نومونه = ټولګے[ليک](["حسن"، "مريم"])
نمرې = ټولګے[پوره شمېره]([۱۸، ۲۰])
وليکه(نومونه.کسان[۰])
وليکه(مجموعه(نمرې.کسان))
```

The program prints `حسن` and `38`. If the declaration leaves the type open, write the type arguments at construction. For example, `ټولګے[ليک]([])` is a class ready to hold names. You can pass one to a standalone function with a parameter such as `ډله: ټولګے[T]` and a matching `[T]` after the function name. A class of marks cannot be passed where a class of names is required.

Multiple parameters and trait bounds follow the generic function rules. Each concrete record type uses one layout slot. Up to 32 record applications may be active while resolving a type. Put operations in standalone functions for now. Generic enums and methods inside generic records are unsupported.

## Development preview · Keys and unique values

In a project, import the dictionary and set modules. A dictionary lets you find a pupil by number. A set lets you list each name once.

```text
راوړه قاموس
راوړه ټولګه

تش_لست: قاموس[پوره شمېره، ليک] = قاموس.نوے()
کسان = قاموس.وساته(تش_لست، ۲، "حسن")
وګوره قاموس.راواخله(کسان، ۲)
    شته(نوم)
        وليکه(نوم)
    نشته
        وليکه("دا نمبر نشته")

نومونه: ټولګه[ليک] = ټولګه.نوے()
لومړے = ټولګه.ورزيات_کړه(نومونه، "حسن")
دويم = ټولګه.ورزيات_کړه(لومړے، "حسن")
وليکه(اوږدوالے(ټولګه.ارزښتونه(دويم)))
```

This prints `حسن` and `1`. In the terminal catalog, `K` means the key type, `V` the stored value type and `T` the set item type. Choose an integer, decimal, character, Boolean or text for a key or set item. The stored value may also be a record or a list. A bare `قاموس` still maps text to integers.

- `وساته` replaces an existing entry. `راواخله` returns an option, so a stored zero stays distinct from a missing mark.
- For a set, test membership with `شته` and combine sets with `ګډ`, `شريک` or `فرق`. These operations still accept integer arrays.
- Both modules use `لرې_کړه` to remove an entry. Updates return a new collection and keep the original intact.
- Use `د هر` on `قاموس.کيلۍ(کسان)` or `ټولګه.ارزښتونه(دويم)` to read a sorted snapshot. Text uses exact UTF-8 order. Numeric values use numeric order.

## Development preview · Passing a function

A filter can receive the rule for accepting a mark. Enter `kar` with explicit Roman conversion for `کار`. In a type, this word describes the rule's inputs and result. Here it takes one integer and returns a Boolean.

```text
کار_وکړه لوړې(نمرې: پوره شمېره) -> هو_نه
    نمرې >= ۸۰

کار_وکړه وازمويه(شرط: کار(پوره شمېره) -> هو_نه، نمرې: پوره شمېره) -> هو_نه
    شرط(نمرې)

قاعده = لوړې
وليکه(وازمويه(قاعده، ۸۰))
وليکه(قاعده(۷۹))
```

This prints `سم` and then `ناسم`. Writing `لوړې` selects the function. Writing `لوړې(۸۰)` runs it. You can reuse a function value, return it from a function or pass it to a library operation such as `لړۍ.چاڼ` in a project importing `لړۍ`.

Calls through a value take all the arguments in order and borrow them. Assignment transfers the value. Write `بله = نقل(قاعده)` to keep both names. Use a direct call to select named arguments, omit default arguments or transfer ownership to a parameter.

### Keep a value for the next call

To make a filter with a configurable threshold, give the threshold to a two-argument function once. The result is a closure, a function that remembers the supplied value.

```text
کار_وکړه حد_پوره_دے(حد: پوره شمېره، نمرې: پوره شمېره) -> هو_نه
    نمرې >= حد

حد = ۹۰
شرط = کار(حد_پوره_دے، قرض(حد))
وليکه(شرط(۸۹))
وليکه(شرط(۹۰))
```

The output is `ناسم` followed by `سم`. The closure remembers the first argument. Each call supplies the second. Capture more leading arguments by adding a capture for each one.

| Capture | When to use it |
| --- | --- |
| `قرض(حد)` | Call locally or pass directly to a synchronous library algorithm. Keep the original unchanged until the last call. |
| `نقل(حد)` | Store a copy so later changes to the original have no effect. You can return this closure. |
| `انتقال(نوم)` | Give the closure ownership of a text value that you no longer need. You can return this closure too. |

Use a fresh immutable name for a borrowing closure. If you want a filter that another Jaba function can store or use later, capture with `نقل` or `انتقال`. The current form uses a named function as its body.

## Outcomes and input in v0.2

Use `نتيجه[T، E]` for successful data or an error. `نتيجه[T]` defaults to text errors. Use `امکان[T]` for values that may be missing. Supply the complete type on a declaration or return signature when constructing a failure or absence. For example, `x: امکان[ليک] = نشته`. Handle it in the same scope or pass it on.

| Form | Meaning |
| --- | --- |
| `کامياب(x)`, `غلطي(e)` | Construct a successful or failed result. `ناکام(e)` is another spelling for a failed result |
| `شته(x)`, `نشته` | Construct a present or absent option |
| `کوشش_وکړه(x)` | Consume an outcome. On success yield its value. On failure or absence return early from a function with a compatible annotated result |
| `ولوله()` | Return `نتيجه[امکان[ليک]]`. A blank line is present, EOF is absent and read errors are failures |
| `فايل_ولوله(path)` | Borrow a text path, read UTF-8 and return `نتيجه[ليک]`. Relative paths use the program's current directory |
| `کرښې(text)` | Return an array of lines with LF or CRLF removed. A final terminator adds no extra line |
| `ولټوه(items، x)` | Borrow an array and matching element. Return the first zero-based position as `امکان[پوره شمېره]` |

The file and terminal readers limit each input to 16 MiB. Invalid UTF-8 reports the first bad byte. Terminal input strips one line ending. Reading a file preserves the original line endings.

## Decimal arithmetic in v0.2

An `اعشاري شمېره` stores millionths in a signed 64-bit integer. The range is −9223372036854.775808 through 9223372036854.775807. Write at least one digit on each side of the ASCII dot, with at most six fractional digits. Use a single digit family. Display uses ASCII and keeps one digit after the point for whole values.

Use two decimals for arithmetic, equality and ordering. Power takes a decimal base and a nonnegative integer exponent. All operations check representability, including intermediate multiplications in exponentiation by squaring. Use an explicit rounding operation to accept loss of precision.

| Function | Example | Result |
| --- | --- | --- |
| Convert a whole number | `اعشاري_کړه(2)` | 2.0 |
| Round to 0–6 places | `ګرد_کړه(2.555، 2، "نږدې")` | 2.56 |
| Divide and round once | `اعشاري_تقسيم(1.0، 3.0، 2، "نږدې")` | 0.33 |
| Convert to a whole number | `پوره_کړه(-2.8، "پرېکول")` | −2 |

Use `"نږدې"` for nearest with ties to even or `"پرېکول"` for truncation toward zero. Plain division of 1.0 by 3.0 fails because the exact answer needs more than six places.

## Ownership in v0.2

| Form | Effect |
| --- | --- |
| `y = x` | Copy an integer, decimal, character or Boolean. Transfer an owned value, including text, arrays and records |
| `y = انتقال(x)` | Explicitly request the same transfer rules |
| `y = نقل(x)` | Duplicate the value, including owned fields. A borrowed source stays valid |
| `r = قرض(x)` or `r = حواله(x)` | Read the current value through a local shared reference |
| `بدلېدونکی r = حواله(x)` | Exclusively borrow a mutable owner. Assign to r to replace x |
| `کار_وکړه f(مالک x: ليک)` | Accept ownership of text. Omitting مالک borrows the argument |

A reference stays local. The compiler checks each path to the last use, including loop back-edges. End a reader's use before editing the value. Use a copy to keep a snapshot across edits.

## Traits and generic functions in v0.2

Use `خاصيت` to declare a set of method signatures. Each one needs a first parameter `خپل`, types for additional parameters and an explicit return type. Use `-> تش` for a method with no result. Implement each signature once inside `عملي_کړه Trait د Type`. Keep the parameter names, ownership and types identical. The receiver is a shared borrow. Only locally declared structures and enumerations can implement traits.

Use `کار_وکړه f[T: Trait, U](x: T, y: U)` to require a trait on T and leave U unconstrained. Supply concrete types in brackets at every call in released versions. See the [student and teacher example](learn.md). The compiler checks the body for each requested combination of types. Unused generic bodies are parsed but may still have type errors. Calls use static dispatch. This version supports up to 256 distinct function specializations and 112 named or outcome types in a compilation.

## Collections and text in v0.4

| Source · Roman input | Result and cost |
| --- | --- |
| `لوے(xs)` · loy and `وړوکے(xs)` · warokay | Maximum or minimum as an option. Linear scan, no change to the array |
| `ترتيب_کړه(xs)` · tarteeb_ka | Sort a mutable array stably in ascending order. O(n log n) comparisons and O(n) storage |
| `سرچپه_کړه(xs)` · sarchapa_ka | Reverse a mutable array. O(n) time and storage |
| `د_ترتيب_شمېرې(xs)` · da_tarteeb_shmere | Return the original zero-based indices in stable sorted order. Use these to read related arrays |
| `ورزيات_کړه(xs, item)` · warzyaat_ka | Append to a mutable array, consuming an owned element. Reuses unique array storage when possible. Growth or a shared snapshot may require O(n) copying |
| `بدل_کړه(s, old, new)` · badal_ka | Return text with non-overlapping literal matches replaced. Empty search keeps the original |
| `صفا_کړه(s)` · safa_ka | Trim Unicode whitespace at both ends |
| `جلا_کړه(s, sep)` · jala_ka | Split on a literal separator, retaining empty fields. An empty separator selects grapheme clusters |
| `يوځاے_کړه(xs, sep)` · yozay_ka | Join an array of text with a separator |
| `شمېره_ولوله(s)` · shmera_walola | Return a checked signed integer or a text error with a zero-based byte offset. One digit family per value. Trim before parsing if needed |

Text order compares the original UTF-8 spelling. Operations preserve distinct Pashto letters. Replacements and joins limit output to 16 MiB and splitting permits one million parts. Array changes require a mutable owner or exclusive reference. A live shared borrow prevents modification.

## Standard modules

[Search library calls and examples](library.md) by Pashto name, Roman hint or dependency.

From a project, write `راوړه وخت` and call `وخت.اوس()`. A project file with the same module name takes precedence over the standard module. Use `jaba کتابتون` or `jaba kitabtoon` to list signatures offline. A search such as `jaba kitabtoon awsat` finds the Pashto name and the required arguments. See `examples/stats` for selective imports, aliases and failure handling.

| Module | Examples and rules |
| --- | --- |
| UTF8 | `بايټونه` encodes text as integers. `وليکه` decodes the array and returns a checked result with a zero-based byte offset on failure. `حرفونه` counts Unicode scalar values |
| ليک | `برخه_واخله(s, start, end)` selects graphemes in a half-open range. `يو_شان` returns NFC. `پرتله` compares original spelling. `لوری` adds display isolation around a label. `بڼه` returns an error for a bad pattern, absence for no match, or the match followed by its captures. An unmatched capture is empty |
| حساب | `لويه_جمع` and `لوے_ضرب` accept signed integer text up to 32,768 bytes. `جذر` and `لوګ` check domain errors. Trigonometric arguments use radians. Transcendental functions use floating-point intermediates then round to six decimal places |
| احصايه | `اوسط`, `منځ`, `سلنه` and `توپير` take integer samples. An empty sample is an error. Percentiles interpolate linearly from 0 to 100. Population variance is zero for one observation. `تکرار` returns alternating value and count, sorted by value |
| تصادفي | Version 1 uses SplitMix64 with rejection sampling. `شمېره(seed, limit)` selects an integer from zero up to but excluding limit. Shuffle and sampling without replacement use the same seed rules. Only use this for repeatable simulations |
| وخت | `اوس` is Unix time in seconds. `سيمه` converts seconds to an RFC 3339 timestamp in a named time zone. `ثانيې` parses a timestamp. `تېر_وخت` is elapsed microseconds from the first call. `نېټه` checks a Gregorian date and writes it with Pakistani Pashto digits |

Standard functions borrow all inputs. Text and array results own their values. Treat each `نتيجه` and `امکان` separately. The catalog's extra Pashto spellings are provisional.

### Collections and algorithm arguments

Use `jaba kitabtoon` with the module name to see the exact signature of each operation. The following modules accept integer arrays unless indicated. They return new values and keep the source valid. Optional values distinguish absence from an empty result.

| Import | Operations |
| --- | --- |
| `راوړه قاموس` | Create a text-to-integer dictionary with `قاموس.نوے()`. Set or replace an entry with `وساته`, look up with `راواخله`, remove with `لرې_کړه` and iterate the sorted key list from `کيلۍ`. A stored zero is present. Updates copy the map |
| `راوړه ټولګه` | Check membership with `شته`. Union, intersection and difference return sorted unique items |
| `راوړه کتار` | A bounded append reports a full queue. Inspect the first or last value before removing it. Removing from the front implements FIFO, removing from the back implements a stack. Priority removal deletes a maximum. Removal returns the remaining array or absence on empty input |
| `راوړه لړۍ` | Copy a half-open slice, reserve additional storage, insert or remove an element, or search a sorted array. Binary search checks ordering in linear time first and returns the first equal index. Enumerate, zip and group produce alternating pairs of indices and values, paired values or values and run lengths. Zip stops at the shorter input |
| `راوړه UTF8` | `دوه_برخې` decodes two chunks together, even when a letter crosses the boundary. `زېرمه` copies a bounded byte range and permits a short final read |

Pass a named integer function as the final argument to `واړوه` (map), `چاڼ` (filter), `ووېشه` (stable partition), `راټول_کړه` (fold) or `په_ترتيب` (stable sort). Predicates and strict less-than comparators return Boolean values. A fold starts with the supplied accumulator. Use `لږ_واړوه(xs, 3, f)` to evaluate at most the first three elements. It returns a checked result. Callbacks run synchronously and cannot be retained. A callback fault stops the operation.

## Files, paths and processes

Run `jaba kitabtoon فايل` for typed signatures. Most operations return `نتيجه`. Match both branches with `وګوره` or propagate the error with `کوشش_وکړه`. Use the same Pashto spelling for the module in a project import.

| Module | Calls and behavior |
| --- | --- |
| فايل | Development builds add `بدل_کړه(path, text)` · badal_ka. In a trusted directory, stage up to 16 MiB of UTF-8 beside the destination, sync it, then replace the directory entry. Returns a checked byte count. Refuses an existing symbolic link, directory or read-only file. A write failure before replacement preserves the previous file. |
| فايل | `ولوله` reads UTF-8. `وليکه` replaces file content and `ورزيات_کړه` appends. Both return the byte count. Each transfer is limited to 16 MiB. `اندازه` reports bytes. |
| فايل | `پوښۍ` creates directories. An empty path returns a checked error. Pass `"."` for the current directory. `فهرست` lists at most 65536 immediate names in sorted order. `لنډمهاله` creates a private file in the chosen directory. Remove it with `لرې_کړه` when finished. `بدلون` polls size and modification time until a change, deletion or deadline. It may miss short-lived changes. |
| لار | `يوځاے_کړه` joins path components. `برخې` returns parent and filename. `وروستاړی` returns the final extension. `سمه_کړه` simplifies dot components lexically without following links. `پروژه` locates the nearest enclosing project manifest's directory. |
| نظام | `نوم` returns platform and architecture. `چاپېريال` distinguishes a missing variable from empty text. `پوښتنه` writes and flushes a prompt before reading a line. An empty line gives `شته("")`, EOF gives `نشته`. `خبرتيا` writes a line to standard error. `وتل` cleans up and exits with a status from 0 through 255. |
| نظام | `چلوه` takes an executable name, a list of arguments, text for standard input and a deadline of 1 to 60000 milliseconds. It runs the direct child without a shell. Success returns three strings containing the exit code or signal description, stdout and stderr. Captured streams use temporary files with a 16 MiB read limit each. Timeout stops and reaps the direct child. |
| TOML | `قيمت` takes the document and a dotted field name. Missing fields and parse errors are checked failures. |
| اختيارونه | `ولوله` accepts an argument list and allowed switches, for example `["--debug","--file="]`. The trailing equals sign requires a value. The result preserves order, normalizes values to `--file=value` and keeps subcommands and positional arguments. A standalone `--` stops flag parsing. `مرسته` builds a usage line. |

For example, run `jaba wachalawa -- --file "زما ټولګی/ټول.txt"` from a project. The checked result of `نظام.ارزښتونه()` contains two items. The first is `--file` and the second is the complete filename.

## Data formats and storage

All format and database operations report errors through `نتيجه` except `SQL.نسخه()`, which returns the SQLite library version. Check the exact signatures with `jaba kitabtoon` and a module name.

### JSON and CSV

Use a JSON Pointer such as `/names/0` to select a value. The empty pointer selects the root. `JSON.قيمت` returns encoded JSON, `JSON.ليک` returns decoded text and `JSON.شمېره` requires a signed integer. A missing key and a value of the wrong type give different errors that include the pointer. Use doubled braces for literal braces inside Jaba strings. Use `JSON.سينګار_کړه` for indented output, `JSON.قطارونه` for a bounded stream of documents and `JSON.لړۍ` to combine encoded documents into one array.

`CSV.ولوله(text,",")` produces one JSON array of strings per row. `CSV.سرليک` uses the first row as unique field names and produces one JSON object per remaining row. `CSV.وليکه` reverses the array form. Use `"\t"` for TSV. Fields containing delimiters, newlines or quotes are quoted. Invalid quoting and unequal row widths are errors. Records have a maximum of 65536 rows and 16 MiB of encoded output.

### Binary data and archives

`بايټ.وليکه(n,width,big)` encodes a signed integer in 1, 2, 4 or 8 bytes. `بايټ.شمېره(xs,start,width,big)` reads it back at a zero-based offset. Use `سم` for big-endian, `ناسم` for little-endian. `شپاړس` and `ولوله` convert hex, while `واړوه` and `راواړوه` convert standard Base64. Byte lists contain integers from 0 through 255.

Use `زېرمه.کم_کړه` to compress with gzip. Give `زېرمه.خلاص_کړه` the compressed bytes and the maximum output size. `زېرمه.فهرست` lists regular files in a tar archive up to a given count. `زېرمه.ولوله` takes an archive path, member name and output limit. It copies one file into memory. No member paths are created on disk. Binary output is capped at 2 MiB.

### Local SQLite

Supply trusted, single-statement SQL and pass values separately using `?` placeholders and JSON array parameters. Text, integers, finite real numbers, Boolean values and null are supported. SQLite stores Booleans as integers. A strict table can validate numeric CSV fields.

| Call | Behavior |
| --- | --- |
| `ډېټابېس.چلوه(db,statement,params)` | Execute a statement and return the change count. Pass `"[]"` for no parameters. |
| `ډېټابېس.درج_کړه(db,statement,rows)` | Bind a list of JSON arrays to the same statement in one transaction. A failed row rolls back every change. |
| `ډېټابېس.ولټوه(db,query,params,limit)` | Open read-only and return one JSON object per row. Use unique column names and a row limit from 1 through 65536. An empty list means the query succeeded with no matches. |
| `SQL.بدلون(db,version,statements)` | Apply the next numbered migration atomically, starting at 1. Return false for a version already applied. |

Each call closes its connection. Use a file path for persistence. SQLite ships in the runtime archive. Connection pooling, network databases and database-specific types require separate adapters. No external driver is needed for the classroom exercise.

## Local services and connectivity

The network calls below return checked results and block the calling thread. Socket and HTTP calls accept a deadline in milliseconds from 1 through 60000 and an explicit byte cap up to 16 MiB. The separate name lookup uses the operating system resolver.

| Module | Examples and result |
| --- | --- |
| شبکه | `پته` parses a numeric socket address. `پتې` resolves a host and port. `TCP(address,text,ms,bytes)` sends UTF-8, closes the write half and reads until EOF. `UDP` exchanges a single datagram with the selected peer. |
| URL | `يوځاے_کړه` resolves a relative link. `پوښتنه(url,key,value)` appends a percent-encoded pair. `قيمت(url,key)` returns the first matching decoded value or absence. |
| HTTP | `راواخله(url,headers,ms,bytes)` sends GET with a list of header lines. `ولېږه(url,text,ms,bytes)` sends a plain text POST. Each returns three strings containing status, UTF-8 body and headers. A 404 is a response. A failed connection is an error. The client accepts HTTP and HTTPS, verifies certificates against the bundled roots and follows up to four redirects. |
| WebSocket | `ليک(url,text,ms,bytes)` sends one message to a loopback ws endpoint. It returns a pair with `text` and the reply or `close` and the close code. `بايټونه` exchanges byte lists and reports close as an error. Reconnect explicitly. Calls never automatically replay a sent message. |

### Classroom CSV to HTTP

In `examples/classroom`, run the following command. Use a new database or a copy you can change. The program updates marks by name.

```sh
jaba wachalawa -- "زما ټولګی.db" 127.0.0.1:8080
```

When the program prints `قطارونه — 3`, open `http://127.0.0.1:8080/scores` within ten seconds. Expect `[{"mark":12,"name":"حسن"}]`. The program returns 200 and exits. The `HTTP.خدمت` helper serves one GET on a loopback address, accepts up to 64 headers within 16 KiB, rejects request bodies and returns 404 for a different route. Run it again to serve another request.

The register has no header. Each record has a name and a score. Try changing the first mark to 79 and the second to 101. The second row fails the table's range check, so the original first mark remains 12. Restore the file before running the example again.

## Tests and event logs

Import `ازموينه` in a project. The checked assertions `شمېره` and `ليک` take the expected value first, then the actual value. `قطارونه` compares two integer lists and reports the first differing row. `غلطي` looks for an expected fragment of a failure message. Use `کوشش_وکړه` to stop a test function on the first failure.

`ازموينه.خاصيت(77,500,check)` calls a named integer predicate with up to 500 generated integers in the inclusive range −10000 to 10000. Failure gives the seed, trial number and offending value. Repeat with the same arguments to reproduce the sequence. Supply a trial count from 1 through 100000.

- `ازموينه.پوښۍ()` creates a private fixture directory. Save its returned path and remove the fixture using `ازموينه.پاک_کړه(path)`. Cleanup only accepts a live directory made by this helper. Avoid writing unrelated files there.
- `ازموينه.ساعت(1234)` sets the current thread's test clock to Unix second 1234. `تېر_کړه(2)` advances it by two seconds. `اصلي_وخت()` restores the system clock. Real process and network deadlines continue to work.
- `ریکارډ.وليکه(2,1,"سلام حسن",سم)` writes a JSON line to stderr. The first two arguments are event severity and minimum severity. The four levels are 0 for detail, 1 for information, 2 for warning and 3 for error. Use `ناسم` for plain text. A successful result of false means the event was filtered out.
- `ریکارډ.تفصيل("CSV",reason)` adds the source location and operation to an existing error. Native runtime faults include up to 32 caller locations.

To compare the two builds from a source checkout, run `python3 scripts/compare.py target/release/jaba` on Linux with GNU time and Clang 18. Redirect stdout to a JSON file. The harness validates the output of the score program, warms each build three times and records eleven elapsed times including process startup. It measures peak resident memory in a separate run.

## Headless classroom chart

Run `jaba wachalawa` from `examples/chart` in a writable copy. It prints three names and scores and a total of 39. The same program writes `scores.png` with Pashto labels, a numeric scale and an average of 13.00. It can run without a display. On Ubuntu install `fonts-dejavu-core` and `fonts-noto-core` for the graphic. Set `JABA_FONTS` to a colon-separated list of font files to choose a replacement family and fallbacks. If no usable font is found the summary remains readable and the image operation reports a checked error.

| Module | Calls and limits |
| --- | --- |
| انځور | `راپور(names,scores)` returns a text table. `ستنې(path,names,scores,title)` writes a bar chart. `کرښه` draws a line through each row's score. Give each of 1 to 48 names a mark from 0 to 100. The scale ends at 20 if all marks fit, otherwise 100. |
| انځور | `اوږدوالے(text,size,width)` returns shaped width and wrapped height in pixels. `اندازه(path)` returns PNG width and height. `رنګ(path,x,y)` returns red, green, blue and alpha at a zero-based pixel. |
| انځور | `پرې_کړه(src,dst,[x,y,width,height])` crops inside the image. `بدل_کړه(src,dst,width,height)` resizes with bilinear interpolation. Use dimensions up to 4096 pixels and PNG files up to 16 MiB. Output files are replaced. |
| هندسه | `واټن([x,y],[u,v])` measures straight-line distance to six decimal places. `ګډ` compares two rectangles given as origin, width and height. Touching edges count as no overlap. |
| غږ | `چوپ(count)` produces zero samples. `ګډ_کړه` adds two equally sized lists with saturation to the signed 16-bit range. `وليکه(path,samples,rate)` writes mono PCM WAV at 8000 through 192000 Hz. `ولوله(path)` reads mono 16-bit PCM. The limit is one million samples. `وسيله()` lists Linux PCM devices and reports absence explicitly. |

## Structured tasks

The [v0.6.0 compiler](development.md) supports a named call inside `بې_انتظاره`. In `examples/tasks.jaba`, two children double 12 and 15. The parent awaits both and prints 54. Run the same file with `JABA_WORKERS=1 jaba wachalawa examples/tasks.jaba` to exercise cooperative scheduling on one worker.

- `بې_انتظاره(double(12))` schedules a child. Use a named function returning a whole number. Scalars, text and one-dimensional arrays are copied into independent worker storage. Ordinary ownership rules still apply to parameters marked as owned.
- `انتظار(task)` consumes the handle and returns a checked integer. Supply a second argument for a deadline in milliseconds. The deadline requests cancellation on expiry. A child fault becomes an error with its Jaba code.
- `لغوه_کړه(task)` requests cancellation. Await the task to observe completion. Returning from the parent cancels and joins outstanding children before the function exits.
- `تم_شه(ms)` yields for up to 60000 milliseconds. Use zero to give another task a turn. `کارکوونکے()` returns a worker number starting at one, or zero outside a worker.

The scheduler uses 1 through 16 workers based on available parallelism or the optional `JABA_WORKERS` override. A function with children starts a pool if it runs outside an existing worker. Nested tasks reuse the pool. There can be up to 1024 active tasks per pool. Waiting and loop back edges cooperate with cancellation. Blocking foreign functions must return before cleanup can finish.

### Channels

`چينل(1)` creates a FIFO queue with space for one signed integer. Capacity must be 1 through 65536, otherwise the program reports J5012. Pass a channel to a child using a parameter of type `چينل`. The workers share the queue and copy messages.

- `ولېږه(q,42,1000)` waits up to one second for space. It returns a checked Boolean.
- `واخله(q,1000)` waits for an integer. Use zero milliseconds for an immediate attempt. Both operations accept 0 through 60000 milliseconds.
- `بند_کړه(q)` closes the queue and returns true only the first time. Receivers drain pending values before getting the closed-channel error.

Run `jaba wachalawa examples/channels.jaba` to see two senders use a one-slot queue. The total is 27 in either arrival order. Waiting tasks yield to other work. Task cancellation also interrupts waits for TCP and UDP data. Name resolution and connection setup can still occupy the worker.

### Shared counters

Use `counter = تالا(0)` when several tasks must update one integer. Give each function a parameter of type `تالا`. Only the guard inside the block can read or change the protected value.

```text
تالا_کړه(counter) په_نوم g
    خوندي_وليکه(g، خوندي_ولوله(g) + 1)
```

One task at a time can run that update. The block releases the guard on normal exit, early return, a runtime fault or cancellation. Release preserves any completed write. To wait before the block ends, call `خلاص_کړه(g)` first. This consumes the guard. You cannot retain a reference to it. The compiler checks every path to the wait, including calls to other Jaba functions. Keep critical sections short and avoid blocking I/O. A running task checks for cancellation at loop edges but keeps the worker until it releases the guard.

Run `jaba wachalawa examples/locks.jaba`. One child rejects a negative update and returns 0. The other returns 1. The parent acquires the same lock and prints 42.

## Optional windows and audio devices

These operations were tested on Linux with Python 3, PyGObject, GTK 3 and SDL 2. On Ubuntu, install `python3-gi gir1.2-gtk-3.0 libsdl2-2.0-0`. Use a Python interpreter on PATH that includes the system GTK bindings. Offline WAV files, charts and console programs work without these extras. Device operations block their caller, use a separate local helper and return checked results.

From `examples/window`, run `jaba wachalawa`. Type `hassan` and press Tab to replace the Latin text with حسن. Press Tab again to reach the submit button and Space to accept. The program prints سلام حسن.

- `کړکۍ.فورمه(title,label,choices,ms)` (`forma`) returns the submitted text. Pass a list of up to 256 completions like `["hassan=حسن"]` and a deadline from 100 through 300000 milliseconds. A blank entry prompts for a name. Closing without submission produces a checked error.
- `کړکۍ.پېښې(title,label,choices,ms)` (`pekhe`) opens the same form and returns up to 256 event descriptions after it closes. These include keyboard input, completion, pointer coordinates, focus, size changes, submission and timeout. Event records contain input text. Avoid sensitive data.
- `غږ.واوروه(samples,rate)` (`waorawa`) plays 1 through 1,000,000 signed 16-bit mono samples and returns the sample count. The sample rate ranges from 8000 through 192000 Hz.
- `غږ.ثبت_کړه(count,rate)` (`sabt_ka`) starts recording from the default microphone immediately when called. Obtain consent before recording. It returns at most 60 seconds or 1,000,000 samples, whichever is smaller. An unavailable device returns an error. For silent tests set `SDL_AUDIODRIVER=dummy`.

Run `scripts/devices.sh` on Linux with Xvfb, xauth, x11-utils and libxtst6 to repeat both builds using a private display and simulated audio.

## Development build · guarded alternatives

A zero mark counts as a grade. Absence and a missing entry need separate messages. Try changing the first value to `شته(حالت.غيرحاضر)` or `نشته`.

```text
انتخاب حالت
    حاضر(پوره شمېره)
    غيرحاضر

حال: امکان[حالت] = شته(حالت.حاضر(۰))
وګوره حال
    شته(حاضر(نمرې)) که نمرې == ۰ نو
        وليکه("صفر")
    شته(حاضر(نمرې))
        وليکه(نمرې)
    شته(حالت.غيرحاضر)
        وليکه("غيرحاضر")
    نشته
        وليکه("نشته")
```

The first matching arm wins. A false condition continues to the next arm. Keep the second arm for every other mark. Inside parentheses a single name binds a value, so qualify a nested case without fields or write `غيرحاضر()`. For an option holding a pair, use `شته((نوم، نمرې))`. The guard and body can read both names. Use `نقل(نوم)` to keep a copy after the arm ends.

## Development build · expected types

When a declaration gives the full type, omit repeated brackets on a direct call. Both lines below the declarations describe a class of names. The first starts empty and the second gets a copy.

```text
جوړ_کړه ټولګے[T]
    ښکاره کسان: لړۍ[T]

کار_وکړه جوړول[T](کسان: لړۍ[T]) -> ټولګے[T]
    ټولګے(نقل(کسان))

خالي: ټولګے[ليک] = جوړول([])
بل: ټولګے[ليک] = ټولګے(نقل(خالي.کسان))
وليکه(اوږدوالے(بل.کسان))
```

This prints zero. If you omit the annotation, use `خالي = جوړول[ليک]([])`. With multiple type parameters, the declared output must determine every one. This also works on a direct call returned from a function with a declared result. Use explicit brackets for calls nested in other expressions. A method parameter can supply the shape of a literal containing empty lists or `نشته`, including inside `نقل` or `انتقال`.

## Development build · three ways to measure text

For `s = "بِ"`, the letter and its mark take four UTF-8 bytes, two Unicode scalar values and one grapheme cluster. Choose the unit that matches the task. Import `UTF8` and `ليک` with `راوړه` in a project.

| Unit | Count | Select from a to b | When to use it |
| --- | --- | --- | --- |
| UTF-8 bytes | `UTF8.اوږدوالے(s)` | `UTF8.برخه_واخله(s، a، b)` | Byte positions in a file |
| Unicode scalar values | `UTF8.حرفونه(s)` | `ليک.د_حرفونو_برخه(s، a، b)` | Inspecting individual marks |
| Grapheme clusters | `اوږدوالے(s)` | `ليک.برخه_واخله(s، a، b)` | Selecting whole letters with their marks |

Start at zero and leave out position b. Each selection returns `نتيجه[ليک]`. A negative, reversed or out-of-bounds range gives `غلطي`. A byte range must also begin and end on complete scalar boundaries. An empty range at the end succeeds. Text keeps its original sequence of code points until you explicitly normalize it with `ليک.يو_شان`.

### Save a complete file on a native host

Use this operation for an application-owned file. It creates a new file with temporary-file permissions and replaces the path. Other hard links still name the previous file. It does not preserve ownership, extended attributes or ACLs. Coordinate writers separately. Ordinary failures clean up the staged file. A killed process may leave a temporary file and a power failure may lose an unsynced directory change. Browser practice has no filesystem access.

```text
راوړه فايل

وګوره فايل.بدل_کړه("marks.txt"، "۸0")
    کامياب(شمېرې)
        وليکه(شمېرې)
    غلطي(وجه)
        وليکه(وجه)
```

Run in a new writable project with the development compiler. The example writes a two-digit score and prints 3 because the first digit occupies two UTF-8 bytes.

### Read large UTF-8 files in bounded pieces

For a stable regular file on a native host, call `فايل.برخه_واخله(path, byte_offset, byte_limit)` · barkha_wakhla. The checked result contains text. Start at zero. Choose a limit of 4 to 1,048,576 bytes. At the end of each call, advance by `UTF8.اوږدوالے(piece)`. Empty text marks EOF. An offset inside a character, invalid text, a truncated final character or an offset beyond EOF returns an error.

For example, the first four-byte request on `1۲🙂۳` returns `1۲`. Resume at byte 3 to get the emoji. The next offset is 7. Each call reopens the file. Changes between calls can invalidate offsets. A complete Unicode scalar can still be part of a larger grapheme or line. Preserve that context when splitting records. Browser practice has no access to host files.

### Calendar days and report names

Run the `examples/calendar` project on a native host or in browser practice. All three operations work without a wall clock or host files.

| Operation and Roman input | Contract |
| --- | --- |
| `وخت.ورزيات_کړه(day, n)` · warzyaat_ka | Add signed Gregorian calendar days to YYYY-MM-DD. A checked result returns Pashto digits. Years 0001 through 9999 are valid. A leap day must exist. Each of the three components must use a single family of ASCII, Arabic-Indic or Pashto digits. The offset counts whole days independent of local clock changes. |
| `ليک.شمېرې(label)` · shmere | Return display text with Arabic-Indic and Pashto digits mapped to ASCII. Preserve punctuation, combining marks and other characters. Pass the result to `ليک.پښتو_شمېرې` for a uniform Pashto label. Keep the original for strict validation. |
| `لار.ورزيات_کړه(base, name)` · warzyaat_ka | Append one component to a trusted directory. A checked error rejects empty names, either directory separator, colons, control characters, a final space or a final dot (including . and ..). Other host rules such as reserved device names still apply. The operation only builds text and cannot check symlinks or enforce a filesystem boundary. |

For file replacement, cancellation observed after syncing the staged file and before renaming discards the staged data. Cancellation can race with publication. Reopen the destination when the outcome is uncertain. A bounded read checks cancellation at the call boundary. A blocked operating system call can delay either check.

### Select a local JSON route

Use `HTTP.پتې(address, paths, responses, ms)` (pate) on a native host. See `examples/roster/storage/src/routes.jaba` in the development sources. Supply 1 to 32 distinct paths with an equal number of JSON response texts and a 1 to 60,000 ms timeout. The combined JSON limit is 16 MiB. A route starts with a slash, uses at most 8,192 bytes and omits spaces, line breaks, query and fragment. Match the literal request path before the first question mark. A path such as `/report` matches `/report?class=1`.

One call handles one request on a loopback socket. Use only synthetic data. Select an exact GET route, return 404 for an unknown path, 405 for a bodyless POST or 413 for a declared request body. An invalid table or bind failure produces a checked error. A peer ending an incomplete request can receive 400 if still reading. Disconnects can prevent any response. The listener closes on return. Inside a scheduled task, the accept wait yields to siblings and checks for cancellation. The existing single-route `HTTP.خدمت` uses the same implementation. Browser practice has no host socket capability.
