# ژبه · Jaba language contract · v1 draft 1

[Release review](../v1.0.md) · [Grammar](grammar.md) · [Input vocabulary](words.md) · [Library signatures](library.md) · [Limits and experiments](limits.md) · [Compatibility](../compatibility.md)

This draft describes the development implementation at 9200aae. It does not announce a stable language version. The numbered rules below define this draft. The grammar groups them by syntax. The earlier [core plan](../spec.md) records design history, including limits since expanded.

Each rule has a runnable program followed by its exact output, a deliberate rejection with the first diagnostic code, or linked integration tests. `example` names a source in [examples](../../examples/). Run on a trusted checkout from the root with Python 3.12, Ubuntu 24.04 an active environment with `docs-requirements.txt`, and the [native test dependencies](../../scripts/check.sh).

```sh
cargo build --workspace --release --locked --offline
scripts/playground.sh
python3 tests/spec_contract.py target/release/jaba --matrix --suites
```

[The checker](../../tests/spec_contract.py) compares both tables with the compiler sources and checks [the rule index](rules.txt). Omit the flags to run just the numbered examples and link checks. The matrix requires the static bundle. After reviewing an intentional vocabulary or catalog change, run `python3 tests/spec_contract.py --write-tables`, review the diff and revise the draft. An example establishes the stated behavior for that case. It cannot prove every program correct.

## Source, names and layout

### L01

Read a `.jaba` file as UTF-8 in logical order. Accept LF and CRLF. One logical line ends a statement. Inside parentheses or square brackets, continue across lines. A header opens a nonempty suite indented four more ASCII spaces. Dedent to a previous level. Ignore blank lines and comments starting with `#` outside quotes. Use `##` above a declaration for documentation. Accept either comma.

```jaba
## د ټولګي نمرې
نمرې = [
    ۱۲، 15,
    ٨]
که سم نو
    # د ټولو نمرو حساب
    وليکه(مجموعه(نمرې))
```

```output
35
```

### L02

Identifiers begin with underscore or Unicode XID_Start and continue with XID_Continue. Compare names in NFC and distinguish case. Text retains the original scalar sequence. [Roman hints](words.md) require an explicit conversion action. Ordinary Latin identifiers remain valid. The [terminal](../../tests/cli.py) and [language server](../../tests/lsp.py) exercise input, formatting, diagnostics, and source positions.

```suites
cli lsp
```

### L03

Indentation tabs are an error. Direction controls outside comments and literals are rejected. Inside quoted data preserve bytes and report hidden controls as described in [the CLI tests](../../tests/cli.py).

```jaba
که سم نو
	وليکه(۱)
```

```reject
J0002
```

### L04

Reserve `که نو ګنې او يا نه بدلېدونکی ټاکلے کار_وکړه ښکاره پټ واپس ودرېږه دوام د تر منفي` and the six Boolean words below. Match complete multiword operators by context. Built-in names may be shadowed. Print Booleans with canonical spellings.

```jaba
وليکه(سم او صحيح او رښتيا)
وليکه(ناسم يا غلط يا دروغ)
```

```output
سم
ناسم
```

### L05

Each numeric literal uses one digit family, ASCII, Arabic-Indic or Eastern Arabic. Print numbers in ASCII. A character holds one scalar. Text interpolates identifiers left to right, doubles literal braces and supports backslash, quote, newline and tab escapes. `اوږدوالے` counts graphemes in text and elements in arrays.

```jaba
نوم = "حسن"
وليکه("{{{نوم}}}")
وليکه('پ')
وليکه(اوږدوالے("بَ"))
وليکه(١٨ == ۱۸)
```

```output
{حسن}
پ
1
سم
```

## Values and computation

### V01

Integer arithmetic uses checked signed 64-bit values. Power associates right and precedes unary minus. Products precede sums. Division truncates toward zero. Remainder has the dividend's sign. Exponents are nonnegative. Overflow and division by zero are faults. The [operator grammar](grammar.md) gives equivalent word forms.

```jaba
وليکه(۲ جمع ۳ ضرب ۴)
وليکه(۲ ** ۳ طاقت ۲)
وليکه(-۲ ** ۲)
وليکه(-۷ تقسيم ۳)
وليکه(-۷ باقي ۳)
```

```output
14
512
-4
-2
-1
```

### V02

Compare operands of compatible type. Require Booleans for conditions. Negation applies to comparisons. AND precedes OR. Both short-circuit. An inclusive word comparison takes a name or one unsigned number as its threshold.

```jaba
x = ۱۸
وليکه(x ۱۸ يا زيات دے او x د ۲۰ نه کم دے)
وليکه(x ۱۸ يا کم دے او x د ۱۷ نه زيات دے)
وليکه(x د ۱۸ سره برابر دے)
وليکه(x د ۱۸ سره برابر نه دے)
وليکه(سم يا ۱ / ۰ == ۰)
وليکه(ناسم او ۱ / ۰ == ۰)
```

```output
سم
سم
سم
ناسم
سم
ناسم
```

### V03

Decimals store signed 64-bit millionths. A decimal literal has digits on both sides of an ASCII point and at most six fractional digits. Arithmetic requires exact representability unless rounding was requested. `نږدې` chooses nearest with ties to even, `پرېکول` truncates toward zero. The [decimal oracle](../../tests/precision.py) checks conversions, division and rounding.

```suites
precision
```

### V04

A new unmarked binding is immutable. `ټاکلے` defines a scalar constant. `بدلېدونکی` permits reassignment at the same type. An annotation constrains the initial value. Tests and iterations execute in lexical scope. Ranges include both endpoints and skip descending bounds. A continue skips the remainder, a break exits the innermost loop.

```jaba
ټاکلے n = ۳
بدلېدونکی x: پوره شمېره = ۰
د ۱ نه تر n پورې
    x برابر کړه x + ۱
د ۲ نه تر ۱ پورې
    x = ۰
تر څو سم
    x = x + ۱
    که x < ۵ نو
        دوام ورکړه
    ودرېږه
وليکه(x)
```

```output
5
```

### V05

Standalone functions accept positional arguments before named arguments. Evaluate omitted defaults in parameter order. Infer a direct final expression as the result when possible. An explicit return exits immediately. A bare return has type `تش`. Give recursive functions explicit parameter and result types. A parameterless `شروع` supplies the entry in place of top-level statements.

```jaba
کار_وکړه f(x: پوره شمېره، y: پوره شمېره = ۲) -> پوره شمېره
    که x == ۰ نو
        واپس ورکړه y
    x * f(x - ۱، y)
کار_وکړه شروع()
    وليکه(f(۳))
    وليکه(f(y = ۳، x = ۲))
```

```output
12
6
```

## Types and inference

### T01

A list has one element type, including the identity of a record or enumeration. Infer it from the expected type or nonempty elements. Index from zero. Borrow an indexed owned value. Copy explicitly for an independent editable value. Iteration visits each element in order. Append requires a mutable list. Nested arrays may have unequal row lengths.

```example
matrix.jaba
```

```output
50
30
0
16
18
```

### T02

Reject a list containing incompatible elements even when the two record layouts have identical fields.

```jaba
جوړ_کړه A
    n: پوره شمېره
جوړ_کړه B
    n: پوره شمېره
xs = [A(۱)، B(۲)]
```

```reject
J2003
```

### T03

A tuple has at least two ordered, individually typed members. Destructuring evaluates its source once. Require a matching shape. Tuple indexing uses an in-range nonnegative integer literal. One expression in parentheses is grouping.

```example
tuples.jaba
```

```output
راپور
حسن
18
سم
حسن
38
```

### T04

Record fields default to private. A constructor supplies every field once, positional arguments before named ones. Method `خپل` is a borrowed receiver. An enumeration chooses one declared case with matching payload types. Selection borrows its subject. Match a single case body.

```example
event.jaba
```

```output
7
حسن — 18
غيرحاضر
```

### T05

For a direct generic construction or call an expected result may supply all type arguments. Otherwise supply them explicitly. Propagate argument types to nested literals and empty arrays. Specialize constrained parameters only for a type implementing the named trait.

```example
context.jaba
```

```output
0
2
مريم
5
```

### T06

Traits define typed signatures with `خپل` first and an explicit result. An implementation on a local structure or enum supplies each required method exactly once with matching parameter names, types and ownership.

```example
traits.jaba
```

```output
سلام حسن
سلام عمر
```

### T07

Test alternatives in source order. Nested payload names bind the corresponding values. A false guard continues matching. A guarded arm alone cannot establish exhaustiveness. Reject missing cases and unreachable arms. Qualify a nested nullary case or write empty parentheses to distinguish it from a binding.

```example
patterns.jaba
```

```output
صفر
80
غيرحاضر
نشته
مريم
18
```

### T08

Use integer, decimal, Boolean, character or text keys for dictionaries and sets. Bare `قاموس` maps text to integers. Replacing a key or inserting the same item twice keeps a single entry. Lookup returns an option. Operations produce new values. Enumerate sorted snapshots, with text ordered by UTF-8 and numbers by value. See the [container cases](../../tests/containers.py).

```suites
containers
```

## Ownership and outcomes

### O01

Plain scalars copy. Assigning an owned text, list or aggregate transfers ownership. A moved binding cannot be read until reinitialized. `نقل` makes an independent copy. A normal text or array argument is borrowed. `مالک` consumes a value. Shared loans permit reads. A mutable `حواله` on a mutable owner permits exclusive replacement. End a loan at its last use on each path.

```example
loans.jaba
```

```output
حسن
عمر
عمر
حسن
```

### O02

A function value carries its argument and result types. Invoke it positionally. `کار` binds explicit captures to leading parameters. Borrowed captures must remain local to the loan. A copied or transferred value may escape with its closure.

```example
closures.jaba
```

```output
ناسم
سم
سم
مريم — 90
مريم — 100
```

### O03

Check branch joins, loop back-edges, early returns, checked propagation, nested borrows, capture lifetime and exclusive access. Reject conflicting paths before native execution. Each [ownership pair](../../tests/ownership.json) specifies an accepted program, output, invalid change and diagnostic.

```ownership
ownership.json
```

### O04

`نتيجه[T]` carries success or a text error. `امکان[T]` carries a value or absence. Handle checked results. `کوشش_وکړه` extracts success or propagates failure or absence through a compatible annotated return. A blank input line is present, EOF is absent and invalid UTF-8 is a read failure. See [terminal and file cases](../../tests/outcomes.py).

```suites
outcomes
```

## Diagnostics, projects and modules

### D01

A statically invalid reference fails checking. Report a stable code and a located source range. Schema 1 machine diagnostics on stderr use zero-based half-open UTF-8 byte spans and one-based logical lines and columns. Editor protocols negotiate position units separately. Human explanations can change. The [CLI](../../tests/cli.py) and [editor](../../tests/lsp.py) tests cover multiple faults, suggestions, related locations and encoding.

```jaba
نوم = "مريم"
وليکه(نام)
```

```reject
J1001
```

### D02

A runtime fault stops the current execution path with its Jaba code. Keep recoverable operations as checked outcomes. A child fault is observed through its task handle. See [task faults](../../tests/tasks.py) and [checked results](../../tests/outcomes.py).

```suites
tasks outcomes
```

### M01

Resolve an entry from `jaba.toml`. Match a module path to its declaration. Qualified import and selective import support explicit aliases. Only exported members cross the module boundary. Reject cycles, path escapes, private imports and collisions. Report errors against the originating file. See [module cases](../../tests/modules.py) and [project cases](../../tests/projects.py).

```suites
modules projects
```

### M02

Allow only direct declared dependencies in a package. Resolve compatible versions with the same identity. Locked checks verify selected sources and digests. Ordinary check and build do not fetch missing dependencies. Migration previews leave source and locks untouched. See [resolution](../../tests/packages.py) and [migration](../../tests/migrate.py).

```suites
packages migrate
```

## Structured concurrency

### C01

`بې_انتظاره` starts a child with copied supported arguments or shared channel and lock handles. A worker returns an integer. `انتظار` consumes the task handle and returns a checked result. A deadline requests cooperative cancellation. `لغوه_کړه` requests cancellation explicitly. Function exit cancels and joins remaining children. Completion order is unspecified. See [nested and interrupted tasks](../../tests/tasks.py) and [schedule variations](../../tests/schedules.py).

```suites
tasks schedules
```

### C02

A `چينل` queues signed integers in FIFO order up to its capacity. Send and receive return checked results. A zero timeout makes an immediate attempt. Only the first close succeeds. Drain queued items before reporting closure. Cancellation can interrupt a wait. See [channel cases](../../tests/channels.py).

```suites
channels
```

### C03

`تالا` protects an integer. Acquire an exclusive scoped guard to read or update it. Explicit release consumes the guard. Prevent a wait with a live guard on any path, including through a helper. Release on normal exit, early return, fault and cancellation. Completed writes persist. See [guard checks](../../tests/locks.py).

```suites
locks
```

## Library and foreign boundary

### B01

Resolve imported standard operations by [module, spelling, argument and result types](library.md). Use checked or optional outcomes as declared. A five-argument call to each current signature is deliberately rejected by the [matrix fixture](../../tests/matrix.py). The [standard](../../tests/standard.py), [collection](../../tests/containers.py) and [storage](../../tests/storage.py) suites check representative values and failure paths. [Behavior by module](../../docs/reference.md#standard-modules) describes the available operations. A native capability does not authorize host access from browser practice.

```suites
standard containers storage
```

### B02

`وليکه` borrows one printable scalar and prints its representation with a newline. `شمېر` counts matching elements. `مجموعه` sums integers, with zero for the empty array. The borrowed list remains usable.

```example
marks.jaba
```

```output
3
2
39
```

### F01

Use the [version 1 value layout, tags, wrappers and status codes](../../docs/interop.md#version-1-value-contract) for synchronous foreign calls. Borrow aligned initialized inputs for the call. Copy values across the boundary. Return the output to the producer's `jaba_v1_release` exactly once, including error returns. No subsequent pointer use, unwinding across the boundary or cross-thread sharing of slots. Foreign providers require explicit trust. Check and formatting must leave libraries unloaded. See [C and Rust](../../tests/interop.py) and [Python](../../tests/python_bridge.py).

```suites
interop python_bridge
```
