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
