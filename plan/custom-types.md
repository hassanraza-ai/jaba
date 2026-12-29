# Custom types

[Plan](../PLAN.md) · [Type names](types.md) · [Functions](functions.md) · [Ownership](ownership.md)

**Development build.** Structures, methods, enums and exhaustive matching are part of [v0.2](v0.2.md). The [student and teacher example](../examples/traits.jaba) shows the L5 trait and generic function syntax.

## Agreed design

- Structures group fields and methods. Fields are private by default. Ownership and borrowing rules apply to every structure.
- An enumeration represents one of several alternatives. Each alternative can carry its own data.
- Use composition to combine types and traits to share behavior. The initial design leaves out class inheritance.
- Generics support compile-time polymorphism. A function can work with different types that implement a required trait.

## Vocabulary

| Role | Source | Roman input | Status |
| --- | --- | --- | --- |
| Structure | `جوړ_کړه` | `Jorka` | Roman input chosen. Source spelling follows the convention of `کار_وکړه`. |
| Self | `خپل` | `khpal` | Agreed |
| Trait | `خاصيت` | `khasiyat` | Agreed |
| Implement | `عملي_کړه` | `amali_kra` | Agreed |
| Enumeration | `انتخاب` | `Intikhab` | Agreed |
| General type | `قسم` | `Qism` | Agreed |
| Match | `وګوره` | `Wagora` | Agreed |

## Traffic light

A traffic light has three possible colors. The structure holds the current color. Its method checks that color and displays the corresponding instruction.

```text
انتخاب رنګ
    سور
    زېړ
    شين

جوړ_کړه څراغ
    اوسنی_رنګ: رنګ

    کار_وکړه لارښوونه(خپل)
        وګوره خپل.اوسنی_رنګ
            رنګ.سور
                وليکه("ودرېږه")
            رنګ.زېړ
                وليکه("پام کوه")
            رنګ.شين
                وليکه("ځه")
```

The `انتخاب` declaration lists the possible colors. The `وګوره` expression selects a branch based on the current color. Reject a match that leaves out a possible color and list the missing cases.
