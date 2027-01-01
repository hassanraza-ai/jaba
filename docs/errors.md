# غلطي · Fix a mistake

<p dir="rtl" lang="ps">که کمپيوټر يو نوم نه پېژني، د نوم توري د لومړۍ کرښې سره پرتله کړئ. د غلطۍ شمېره او د کرښې ځاے وګورئ.</p>

Start with the file, line and column. Fix the first error and check again. If a working example fails in a different environment, [compare the editions](status.md#which-jaba-am-i-using). A browser message with J6502 means the operation needs a native host.

## J1001 — unknown name

Save the following **deliberately incorrect** text in `name.jaba`.

```text
نوم = "حسن"
وليکه(نام)
```

Run `jaba wagora name.jaba`. Find `J1001` and `2:7`. Line two uses an alif where the declaration uses a waw. Compare the suggested spelling with the declaration. Correct it and run `jaba wachalawa name.jaba`.

```jaba
نوم = "حسن"
وليکه(نوم)
```

You should see `حسن`. Suggestions never change the file.

## Common codes

| Code | What to check |
| --- | --- |
| J0001 | Save as UTF-8 with LF or CRLF |
| J0002, J0003 | Replace indentation tabs with four spaces per level |
| J0004, J0010 | Check the named Unicode code point. Remove hidden direction controls from code |
| J0005, J0011 | Close the quote or parenthesis that begins at the indicated position |
| J0006 | Write the entire number in one digit family |
| J0008, J0103 | Split a large expression into named steps |
| J0105 | Replace a chained comparison with two comparisons joined by `او` |
| J1001, J1003 | Compare spelling with the earlier declaration or pick a new name |
| J2002, J2003 | Use a value within the signed 64-bit range and matching types. `"2"` is text |
| J2006, J2008 | Specify an ambiguous type or check the names and number of arguments |
| J2009 | Add `بدلېدونکی` to the first declaration if the value should change |
| J2010, J2012, J2013 | Check constant arithmetic, keep one entry point and annotate recursive functions |
| J3001, J3002 | Use the new owner after transfer. Keep borrowed values inside the call |
| J4001, J4002 | Use whole numbers for indices. The v0.6 release accepts one dimension. Development builds accept up to four array levels with a matching element type |
| J5001, J5002, J5003 | Check for overflow, a zero divisor or a negative exponent |
| J5004 | Use an index from zero through length minus one |
| J5005, J5007, J5008 | Check the output destination, reduce allocation or bound recursion |

## J2045 — missing type arguments

For a generic call that needs one type, write it directly, as in `جوړول[ليک]([])`. With a development compiler a [complete declaration](reference.md#development-build-expected-types) can provide those types instead. If a type parameter only occurs in the inputs, keep all the brackets. A trait requirement still applies to each inferred type (J2046).

## More detail

Append `--diagnostics=beginner` for examples, `normal` for the default explanation, `expert` for one line or `machine` for JSON lines on stderr. Machine schema 1 uses a half-open UTF-8 byte range, one-based line and scalar column, severity, related location and suggestions. A terminal may visually reorder text. Compare logical positions using `:tokens`.

Exit status 0 means success, 1 rejected source, 2 a command or system tool problem, 3 a program fault and 4 an internal failure. Missing `clang-18` prevents building. A missing `libjaba_runtime.a` means the compiler installation is incomplete. Keep compiler and runtime versions together.

## Development build · matching and fields

J2021 reports the wrong set of constructor arguments. J2025 points to a private field and its declaration. J2027 means the alternative does not belong to this type. J2028 marks an unreachable arm. Move a narrower pattern before a broader one, or remove a branch whose condition is always false. J2029 reports the expected number of payload positions.

J2030 lists alternatives with missing coverage. Include every nested choice. After a [guarded mark](reference.md#development-build-guarded-alternatives), add a branch for the remaining marks without a condition. For J4013, bind a nested field and use a second `وګوره` inside the branch to reduce the number of combinations.

## Development build · results and options

J2031 asks for the missing type of a failure or an absence. J2032 reports that an option was used where a result was expected, or the reverse. J2033 means an early return cannot pass the failure to the enclosing function. Check the error type in its return annotation or use a complete match. J2034 means an outcome may be dropped without handling. Check every branch that reaches the end of its scope.

## Development build · decimals

J2035 means a decimal literal has more than six fractional digits. J5006 means an operation needs rounding, the precision is outside 0–6, or the rounding name is invalid. Try `اعشاري_تقسيم(1.0، 3.0، 2، "نږدې")` for a two-place quotient. Invalid constant arithmetic is diagnosed at compile time with J2010.

## Development build · borrowing and traits

J3004 asks you to bind a reference directly to an existing name. For J3005 check that the original value is mutable. J3006 reports access while another reference is still needed. Finish using that reference before the conflicting operation, or take an independent copy with `نقل`.

J2040 marks duplicate type parameters or a naming conflict. J2041 points to an unknown trait. J2042 reports a repeated implementation. For J2043 compare each method's name, parameters, ownership and result with its declaration. J2044 names a missing method. For J2045 compare the number of type arguments in brackets with the generic function declaration. J2046 means the chosen type needs an implementation of the required trait. J4012 limits expansion of generic functions. Check recursive calls for ever-growing type arguments.

## Projects and modules

J6010 means an import or module name is malformed. Separate names with a single dot. J6011 finds a cycle. Move shared definitions into a third module that both files can import. J6015 asks for an exported module whose full name matches its path. J6016 reports a name collision. Use `په_نوم` to choose a different name. For J6017 check the exact path and file extension. J6018 reports a missing or private member. J6019 keeps executable statements in the entry file.

## External code

J6300 indicates an invalid foreign table. Check the symbol, interpreter, timeout and manifest types. For J6301, compare the arguments with the declaration. The message includes the Pashto alias and external symbol. J6302 requires a public function in the entry file. J6303 protects an existing output folder. Choose an unused directory after `-o`. J6304 identifies an unsupported exported type. See the [adapter guide](interop.md) for the supported values.

## Task checks

J3100 requires a named function call inside `بې_انتظاره`. J3101 requires an integer result. J3102 identifies an unsupported argument crossing the task boundary. J3103 means a task handle would leave the function that owns it. Await the task in that function and return its result. J3001 also catches a second await after the handle was consumed.

J3104 means a guard would be copied, borrowed or moved outside its protected block. J3105 means a read or write needs the guard from `تالا_کړه`. Use the name after `په_نوم`. A guard released with `خلاص_کړه` cannot be used again (J3001).

J3106 points to a possible suspension or nested lock while a guard is live. Move that operation after the block or release the guard on every path leading to it. J3108 points to an exclusive reference passed to another task. Pass an independent value, a channel or a [protected counter](reference.md#shared-counters).

## Tuples in development builds

| Code | How to fix it |
| --- | --- |
| J0113 | Use fresh names on the left, as in `(نوم، نمرې) = راپور`. Move expressions to the right. |
| J2047 | Check that you unpack a tuple. Give it at least two ordinary values. Keep task and synchronization handles separate. |
| J2048 | Match the number of names, types and values at each level of parentheses. |
| J2049 | Use a literal position starting at zero. A pair accepts `[۰]` and `[۱]`. Use an array for an index computed at runtime. |

For generic records on the development branch, J2045 also covers missing or extra record type arguments. If you wrote `Box("حسن")`, try `Box[ليک]("حسن")`. J2046 asks for a type satisfying the declared trait. J4011 points to a recursive field layout. J4012 can also mean the record application exceeds the supported depth or size.

For typed dictionaries and sets in development builds, J2050 means that keys or set items must be scalar values. Use a pupil number as the key and put the full record in the value. J2051 rejects a unit value, lock or channel as the value type. If a new set gives J2006, supply its item type as in `نومونه: ټولګه[ليک] = ټولګه.نوے()`.

In development builds, J2052 means the selected function takes ownership of an argument. A function value currently borrows its arguments. Keep a direct call for an ownership transfer. J2053 means the compiler still needs a function signature. Add parameter and result types to the declaration or write the type on the binding. J2036 checks the complete callback type required by a standard library operation.

For closures in development builds, J2054 asks you to select a named function and an explicit capture mode. Try `کار(f، نقل(x))`. J2055 means a borrowed closure would leave its local scope or be stored somewhere else. Give it a fresh immutable local name, or capture a copy of the source if you need to return the closure. For J3006, finish using the borrowing closure before changing its source.

## Development build · reading an argument error

Save these three lines and run `jaba wagora` on the file.

```text
کار_وکړه وښيه(نمرې: پوره شمېره)
    وليکه(نمرې)
وښيه("۲")
```

J2003 highlights the full quoted value on line three. The message names `نمرې`, gives the required type `پوره شمېره` and the supplied type `ليک`, and points back to the parameter on line one. Write `وښيه(۲)` to pass a number. For text typed by a person, use `شمېره_ولوله` and handle both possible results with `وګوره`.

Calling `وښيه()` instead gives J2008 and names the missing parameter. With `وښيه(نوم = ۲)`, J2008 marks `نوم`. Replace that name with `نمرې`. A duplicate name is marked where it occurs again. Keep positional arguments before named ones.

In an editor with related locations enabled, follow the link to the declaration even if it is in an imported file. The CLI reports UTF-8 byte offsets in machine output. An editor may request UTF-16 positions. Both refer to the same source token, including when an emoji occurs earlier on the line.
