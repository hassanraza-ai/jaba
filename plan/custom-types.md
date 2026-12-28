# Custom types

[Plan](../PLAN.md) · [Type names](types.md) · [Functions](functions.md) · [Ownership](ownership.md)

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
| Enumeration | `قسم` | `qism` | Proposed role for the chosen word |
| General type | `ډول` | `dol` | Retained in this draft pending confirmation of the role of `قسم` |
| Match | `وګوره` | `wagora` | Proposed |

## Example for review

A traffic light has three possible colors. The structure holds the current color. Its method checks that color and displays the corresponding instruction.

```text
قسم رنګ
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

The draft uses indentation for each branch. Review whether `وګوره` (check) or `وټاکه` (choose) better describes selecting a branch by inspecting the value. A separate design decision is whether the compiler must reject a match that leaves out a possible color.
