# Modules and imports

[Plan](../PLAN.md) · [Packages](packages.md) · [Functions](functions.md)

## Agreed design

Modules are private by default. An import brings accessible names into scope. It preserves the visibility rules of the source module.

| Concept | Pashto | Roman input hint |
| --- | --- | --- |
| Module | `برخه` | `barkha` |
| Import | `راوړه` | `rawra` |
| From | `نه` | `na` |
| As | `په_نوم` | `pa_nom` |
| Package | `بنډل` | `bandal` |
| Library | `کتابتون` | `kitabtoon` |

## Simple imports

```text
راوړه حساب
راوړه وخت
راوړه فايل
```

These examples illustrate imports of math, time and file modules. All three names are in the [approved standard library vocabulary](stdlib.md). A project uses the [package manager](packages.md) to declare external dependencies and imports modules in Pashto source.

## Project milestone

Map a dotted name to an exact source path under `src/` with extension `.jaba`. Use `ښکاره برخه` for an exported module. Selective imports follow the shape `د حساب نه راوړه جمع په_نوم زياتول`. Bind aliases in the importing file. Reject cycles, duplicate bindings and access to private members. Keep file resolution within the declared package root. Single-file v0.1.0 rejects imports.

## v0.3 implementation

The [school project](../examples/school/src/main.jaba) imports a public function from a [math module](../examples/school/src/حساب.jaba). The [project loader](../crates/project/src/modules.rs) parses module headers, checks paths, resolves names once per file and keeps original source offsets. Check and runtime diagnostics select the file that owns each location. Imports can be qualified or selective. A module file may declare functions and types. Run statements and top-level constants belong to the entry file. Keep imported names distinct from local bindings. Identifiers beginning with `__jaba_` are reserved in projects.

The loader caps import depth at 64 and file count at 256, with a 4 MiB limit per file. Importing through symbolic links is rejected. External package resolution follows in P3.
