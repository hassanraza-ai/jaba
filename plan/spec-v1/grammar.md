# Syntax · v1 draft 1

[Rules](README.md) · [Parser](../../crates/syntax/src/lib.rs) · [Named data](../../crates/syntax/src/data.rs) · [Generics](../../crates/syntax/src/generic.rs)

Quoted terminals use source order. `|` separates alternatives. Unquoted brackets mean optional, braces mean repetition, parentheses group productions. NAME, NUMBER, STRING, CHAR, NL, INDENT, DEDENT and EOF are lexical tokens under [L01–L05](README.md#l01). The grammar describes syntax before name, type, ownership and capability checks. A parse alone does not imply a valid program.

## Projects and declarations

[M01](README.md#m01) governs imports and visibility. The project resolver processes the header before the core parser. A standalone program can omit it. [V05](README.md#v05) governs functions. [T04–T06](README.md#t04) cover nominal data, specializations and traits.

```ebnf
file = [ module ] { import } { declaration | statement } EOF
module = [ visibility ] "برخه" path NL
path = NAME { "." NAME }
import = ( "راوړه" path | "د" path "نه" "راوړه" NAME ) [ "په_نوم" NAME ] NL
visibility = "ښکاره" | "پټ"
declaration = function | record | enumeration | trait | implementation
function = signature suite
signature = [ visibility ] "کار_وکړه" NAME [ parameters ] "(" [ formals ] ")" [ "->" type ]
formals = formal { comma formal }
formal = [ "مالک" ] NAME [ ":" type ] [ assign expression ]
parameters = "[" parameter { comma parameter } "]"
parameter = NAME [ ":" NAME ]
record = [ visibility ] "جوړ_کړه" NAME [ parameters ] NL INDENT member { member } DEDENT
member = [ visibility ] NAME ":" type NL | function
enumeration = [ visibility ] "انتخاب" NAME NL INDENT variant { variant } DEDENT
variant = NAME [ "(" type { comma type } ")" ] NL
trait = "خاصيت" NAME NL INDENT signature NL { signature NL } DEDENT
implementation = "عملي_کړه" NAME "د" NAME NL INDENT function { function } DEDENT
type = scalar | "تش" | "چينل" | "تالا" | path [ argumentsOfType ] | tupleType | functionType
scalar = "پوره" "شمېره" | "اعشاري" "شمېره" | "هو_نه" | "ليک" | "حرف"
argumentsOfType = "[" type { comma type } "]"
tupleType = "(" type comma type { comma type } ")"
functionType = "کار" "(" [ type { comma type } ] ")" "->" type
```

Type names include `لړۍ[T]`, `امکان[T]`, `نتيجه[T]`, `قاموس[K,V]` and `ټولګه[T]`. `تش` is a unit result. Check arity, scalar restrictions and concrete layout at specialization. Use `خپل` first on methods. Trait signatures have no body. Generic records use standalone operations. See [T01–T08](README.md#t01).

## Statements, patterns and guard scopes

[V04](README.md#v04), [V05](README.md#v05), [T03](README.md#t03), [T07](README.md#t07) and [C03](README.md#c03) cover the forms below. A suite starts after its header. A nested bare payload name binds. Qualify an inner case with no payload or write empty parentheses.

```ebnf
suite = NL INDENT statement { statement } DEDENT
statement = simple NL | conditional | loop | selection | guard
simple = binding | unpack | "واپس" "ورکړه" [ expression ] | "ودرېږه" | "دوام" "ورکړه" | expression
binding = [ "بدلېدونکی" | "ټاکلے" ] NAME [ ":" type ] assign expression
unpack = names assign expression
names = "(" target comma target { comma target } ")"
target = NAME | names
assign = "=" | "برابر" "کړه"
conditional = "که" expression "نو" suite { "ګنې" "که" expression "نو" suite } [ "ګنې" suite ]
loop = "تر" "څو" expression suite | "د" "هر" NAME "په" expression "کښې" suite | "د" sum "نه" "تر" sum "پورې" suite
selection = "وګوره" expression NL INDENT arm { arm } DEDENT
arm = pattern [ "که" expression "نو" ] suite
pattern = [ NAME "." ] NAME [ "(" [ payloads ] ")" ]
payloads = payload { comma payload }
payload = NAME | "(" payload comma payload { comma payload } ")" | nestedCase
nestedCase = NAME "." NAME [ "(" [ payloads ] ")" ] | NAME "(" [ payloads ] ")"
guard = "تالا_کړه" "(" expression ")" "په_نوم" NAME suite
```

## Expressions

[V01–V03](README.md#v01) specify arithmetic, comparisons and short-circuiting. A complete inclusive suffix consumes its internal `يا`. Otherwise `يا` joins conditions. Operators have priority over a name in threshold position. The recursive right operand of power gives right association. Fold repeated sums and products from the left.

```ebnf
expression = conjunction { "يا" conjunction }
conjunction = negation { "او" negation }
negation = "نه" negation | comparison
comparison = sum [ symbol sum | "د" sum relation | threshold "يا" bound "دے" ]
symbol = ">" | "<" | ">=" | "<=" | "==" | "!="
relation = "نه" bound "دے" | "سره" "برابر" [ "نه" ] "دے"
bound = "زيات" | "کم"
threshold = NUMBER | NAME
sum = product { ( "+" | "-" | "جمع" | "منفي" ) product }
product = unary { ( "*" | "/" | "%" | "ضرب" | "تقسيم" | "باقي" ) unary }
unary = ( "-" | "منفي" ) unary | power
power = postfix [ ( "**" | "طاقت" ) unary ]
postfix = atom { "." NAME | "[" expression "]" | [ argumentsOfType ] "(" [ arguments ] ")" }
arguments = argument { comma argument }
argument = [ NAME assign ] expression
atom = NAME | NUMBER | STRING | CHAR | boolean | "(" expression ")" | tuple | list
tuple = "(" expression comma expression { comma expression } ")"
list = "[" [ expression { comma expression } ] "]"
boolean = "رښتيا" | "دروغ" | "سم" | "ناسم" | "صحيح" | "غلط"
comma = "," | "،"
```

A bracketed type application followed by a call specializes a generic declaration. Brackets on a value select an element. Type checking restricts callable targets. A function value takes positional arguments. [O01–O04](README.md#o01) govern ownership operators, partial application and outcome constructors. `کار(f، قرض(x))` is contextual. A declared function named `کار` remains callable. [C01–C02](README.md#c01) give child and channel operations ordinary call syntax with additional static restrictions.
