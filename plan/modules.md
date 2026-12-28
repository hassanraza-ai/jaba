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

## Open grammar questions

Decide how modules map to files, how to expose a module, and where to place the alias in a selective import. Check that the parser can distinguish `نه` in an import from negation and a range marker. Test a private import and a name collision with detailed [diagnostics](diagnostics.md).
