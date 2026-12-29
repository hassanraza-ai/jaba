# Jaba standard library · کتابتون

[Plan](../PLAN.md) · [Modules](modules.md) · [Documentation](documentation.md)

**Design status.** The eleven built-in names, twelve module names and four technical spellings below are approved. This is a plan for a compiled library. The [preview contract](spec-semantics.md) defines the four functions to ship (`وليکه`, `اوږدوالے`, `شمېر`, `مجموعه`). The development build implements all eleven built-ins. See the [classroom checks](v0.4.md) and [current reference](../docs/reference.md).

## Built-ins available without an import

| Task | Pashto | Roman input | Design target |
| --- | --- | --- | --- |
| Print | `وليکه` | walika | Borrow a value and display it with a newline. |
| Input | `ولوله` | walola | Read a line. Distinguish an empty line, end of input and read failure. |
| Length | `اوږدوالے` | ogdwalay | Measure an array in elements and text in grapheme clusters. |
| Count | `شمېر` | shmer | Count occurrences of a given item. |
| Maximum | `لوے` | loy | Return the greatest item, or absence for an empty collection. |
| Minimum | `وړوکے` | warokay | Return the least item, or absence for an empty collection. |
| Sum | `مجموعه` | majmoa | Sum numbers. An empty numeric array gives zero. |
| Sort | `ترتيب_کړه` | tarteeb_ka | Sort a mutable collection in place, preserving the order of ties. |
| Reverse | `سرچپه_کړه` | sarchapa_ka | Reverse the order of elements in a mutable collection. |
| Find | `ولټوه` | walatawa | Return the first matching position as an Option. |
| Replace | `بدل_کړه` | badal_ka | Return new text with matching substrings replaced. |

### A first program for the library guide

```text
نمرې = [12، 15، 12]
وليکه(اوږدوالے(نمرې))
وليکه(شمېر(نمرې، 12))
وليکه(مجموعه(نمرې))
```

Expected output under the preview rules is 3, 2 and 39 on separate lines. This illustrates the difference between the size of a collection and the frequency of one value. Both comma forms are accepted.

## Approved modules

| Module | Purpose | Module | Purpose |
| --- | --- | --- | --- |
| حساب | Mathematics | وخت | Dates and time |
| فايل | Filesystem | ليک | Text |
| شبکه | Networking | تصادفي | Random numbers |
| نظام | Operating system | ډېټابېس | Databases |
| ازموينه | Testing | ریکارډ | Logging |
| انځور | Graphics | غږ | Audio |

Keep `JSON`, `HTTP`, `SQL` and `UTF8` recognizable in source and documentation. Roman hints support [typing](input.md). They are separate from the saved Pashto function names.

## Long-term coverage and release order

| Stage | Design guide | Milestone |
| --- | --- | --- |
| 1 | [Core, collections and Pakistani Pashto text](stdlib-core.md) | Build a classroom marks report from terminal input and a UTF-8 file. |
| 2 | [Data, systems and connectivity](stdlib-systems.md) | Import a CSV file into a local database and serve the result as JSON over HTTP. |
| 3 | [Media, application tools and quality](stdlib-apps.md) | Display a chart with Pashto labels, export an image and test the workflow without a display. |

The stages group use cases. Basic testing and diagnostics belong in the first stage. Aim to ship the core with the toolchain. Evaluate optional, separately installable components for large platform dependencies such as media backends and database drivers. Keep one searchable library reference across both.

## Library conventions

Ordinary names can shadow built-ins. The preview suggests a rename for a collision. Module support will allow import aliases. Resolve the text type and the module `ليک` by context. Arrays start at zero. Count grapheme clusters for user-visible length, preserve original byte spans for diagnostics and specify units on future slicing operations. Follow the [numeric rules](spec-semantics.md). See [optional libraries](extensions.md) and [interoperability](interop.md).
