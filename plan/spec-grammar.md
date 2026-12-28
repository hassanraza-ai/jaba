# Core grammar in EBNF

[Specification](spec.md) · [Source tokens](spec-source.md) · [Semantic rules](spec-semantics.md)

**Draft.** Each production occupies one line. Spaces between grammar symbols mean sequence. A vertical bar selects alternatives. Square brackets mean optional, braces mean zero or more and parentheses group terms. Quoted text denotes exact source tokens. Uppercase names come from the source scanner. NAME is an identifier allowed at its current position. A suite consumes the header's NL.

```ebnf
program = { item } EOF
item = importDecl | function | structure | enumeration | statement
importDecl = "راوړه" path [ "په_نوم" NAME ] NL
path = NAME { "." NAME }
visibility = "ښکاره" | "پټ"
function = [ visibility ] [ "بې_انتظاره" ] "کار_وکړه" NAME "(" [ parameters ] ")" [ "->" typeName ] suite
parameters = parameter { comma parameter }
parameter = NAME [ ":" typeName ] [ assignOp expression ]
typeName = "پوره" "شمېره" | "اعشاري" "شمېره" | path
structure = [ visibility ] "جوړ_کړه" NAME NL INDENT member { member } DEDENT
member = function | [ visibility ] NAME ":" typeName NL
enumeration = [ visibility ] "انتخاب" NAME NL INDENT variant { variant } DEDENT
variant = NAME [ "(" typeName { comma typeName } ")" ] NL
suite = NL INDENT statement { statement } DEDENT
statement = simple NL | conditional | loop | selection
simple = binding | returnStmt | "ودرېږه" | "دوام" "ورکړه" | expression
binding = [ "بدلېدونکی" | "ټاکلے" ] NAME [ ":" typeName ] assignOp expression
assignOp = "=" | "برابر" "کړه"
returnStmt = "واپس" "ورکړه" [ expression ]
conditional = "که" expression "نو" suite { "ګنې" "که" expression "نو" suite } [ "ګنې" suite ]
loop = "تر" "څو" expression suite | "د" "هر" NAME "په" expression "کښې" suite | "د" sum "نه" "تر" sum "پورې" suite
selection = "وګوره" expression NL INDENT arm { arm } DEDENT
arm = pattern suite
pattern = path [ "(" NAME { comma NAME } ")" ] | boolean | NUMBER | CHAR | STRING
expression = conjunction { "يا" conjunction }
conjunction = negation { "او" negation }
negation = "نه" negation | comparison
comparison = sum [ symbolCmp sum | "د" sum relation | threshold "يا" bound "دے" ]
symbolCmp = ">" | "<" | ">=" | "<=" | "==" | "!="
relation = "نه" bound "دے" | "سره" "برابر" [ "نه" ] "دے"
bound = "زيات" | "کم"
threshold = NUMBER | path
sum = product { ( "+" | "-" | "جمع" | "منفي" ) product }
product = unary { ( "*" | "/" | "%" | "ضرب" | "تقسيم" | "باقي" ) unary }
unary = ( "-" | "منفي" ) unary | power
power = postfix [ ( "**" | "طاقت" ) unary ]
postfix = atom { "(" [ arguments ] ")" | "." NAME | "[" expression "]" }
arguments = argument { comma argument }
argument = [ NAME assignOp ] expression
atom = NAME | NUMBER | STRING | CHAR | boolean | "(" expression ")" | "[" [ expression { comma expression } ] "]"
boolean = "رښتيا" | "دروغ" | "سم" | "ناسم" | "صحيح" | "غلط"
comma = "," | "،"
```

## How to read overlapping forms

- Recognize a complete operator phrase before a free identifier at the same position. Match a multiword form only if all its parts occur. A named argument starts with a name and an assignment operator inside a call.
- In `عمر 18 يا زيات دے`, read the threshold and the fixed suffix as one inclusive comparison. Outside the complete suffix, `يا` joins two conditions. Use a symbolic comparison for a complex inclusive threshold in this draft, such as `عمر >= حساب(10)`. Decide whether to extend the phrase to arbitrary expressions without conflicting with calls and subtraction.
- At a loop header, recognize `د هر` before a numeric range. A range's `نه` follows the lower bound. In an import the selective form with `نه` is deferred. At the start of a condition `نه` is negation.
- Bind `ګنې` to the conditional at the same indentation. Treat the two-word `ګنې که` as a continuation of that conditional. Distinguish the words in source order even when rendered in mixed text.
- An unqualified pattern name denotes a variant in the matched type. Names in its payload bind values locally. Treat `خپل` as a contextual name in methods. Do not allow interpolation in literal patterns.
