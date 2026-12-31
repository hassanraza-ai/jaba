# Core grammar in EBNF

[Specification](spec.md) · [Source tokens](spec-source.md) · [Semantic rules](spec-semantics.md)

**v0.1.0.** Each production occupies one line. Spaces between grammar symbols mean sequence. A vertical bar selects alternatives. Square brackets mean optional, braces mean zero or more and parentheses group terms. Quoted text denotes exact source tokens. Uppercase names come from the source scanner. NAME is an identifier allowed at its current position. A suite consumes the header's NL.

```ebnf
program = { item } EOF
item = function | statement
visibility = "ښکاره" | "پټ"
function = [ visibility ] "کار_وکړه" NAME "(" [ parameters ] ")" [ "->" typeName ] suite
parameters = parameter { comma parameter }
parameter = NAME [ ":" typeName ] [ assignOp expression ]
typeName = scalar | "لړۍ" "[" scalar "]" | "تش"
scalar = "پوره" "شمېره" | "ليک" | "هو_نه" | "حرف"
suite = NL INDENT statement { statement } DEDENT
statement = simple NL | conditional | loop
simple = binding | returnStmt | "ودرېږه" | "دوام" "ورکړه" | expression
binding = [ "بدلېدونکی" | "ټاکلے" ] NAME [ ":" typeName ] assignOp expression
assignOp = "=" | "برابر" "کړه"
returnStmt = "واپس" "ورکړه" [ expression ]
conditional = "که" expression "نو" suite { "ګنې" "که" expression "نو" suite } [ "ګنې" suite ]
loop = "تر" "څو" expression suite | "د" "هر" NAME "په" expression "کښې" suite | "د" sum "نه" "تر" sum "پورې" suite
expression = conjunction { "يا" conjunction }
conjunction = negation { "او" negation }
negation = "نه" negation | comparison
comparison = sum [ symbolCmp sum | "د" sum relation | threshold "يا" bound "دے" ]
symbolCmp = ">" | "<" | ">=" | "<=" | "==" | "!="
relation = "نه" bound "دے" | "سره" "برابر" [ "نه" ] "دے"
bound = "زيات" | "کم"
threshold = NUMBER | NAME
sum = product { ( "+" | "-" | "جمع" | "منفي" ) product }
product = unary { ( "*" | "/" | "%" | "ضرب" | "تقسيم" | "باقي" ) unary }
unary = ( "-" | "منفي" ) unary | power
power = postfix [ ( "**" | "طاقت" ) unary ]
postfix = atom { "(" [ arguments ] ")" | "[" expression "]" }
arguments = argument { comma argument }
argument = [ NAME assignOp ] expression
atom = NAME | NUMBER | STRING | CHAR | boolean | "(" expression ")" | "[" [ expression { comma expression } ] "]"
boolean = "رښتيا" | "دروغ" | "سم" | "ناسم" | "صحيح" | "غلط"
comma = "," | "،"
```

## How to read overlapping forms

- Recognize a complete operator phrase before a free identifier at the same position. Match a multiword form only if all its parts occur. A named argument starts with a name and an assignment operator inside a call.
- The inclusive suffix in `عمر 18 يا زيات دے` consumes `يا` as part of the comparison. Otherwise it joins conditions. For a compound threshold, bind it to a temporary name or use a symbol. A threshold must be one name or unsigned numeral. Infix operators take priority over threshold names.
- At a loop header, recognize `د هر` before a numeric range. A range's `نه` follows its lower bound. At the start of a condition `نه` negates the following comparison.
- Bind `ګنې` to the conditional at the same indentation. Read `ګنې که` as its continuation. Consume an assignment only at a statement head or in a parameter or argument list. No chained assignments.
- Treat a function name as a callable only, with no first-class function values in this preview. A type annotation is contextual. `تش` means unit and is legal only as a result type. The six Boolean spellings are literal tokens even when they appear after an assignment.
- See the [later milestones](roadmap.md) for module, enum, match, structure, trait, async and interoperability forms. They are outside the preview grammar.

## Development extension · v0.7 arrays

Retain the earlier grammar for released programs. Development builds extend the array production as follows.

```text
arrayType = "لړۍ" "[" elementType "]"
elementType = scalar | namedValueType | arrayType
```

Here a named value type is a resolved structure or enumeration. A nested annotation and an inferred literal follow the same [depth and identity rules](spec-semantics.md). Index expressions chain left to right.

## Development extension · v0.7 tuples

```text
tupleType = "(" type comma type { comma type } ")"
tuple = "(" expression comma expression { comma expression } ")"
unpack = tuplePattern assignOp expression
tuplePattern = "(" binding comma binding { comma binding } ")"
binding = NAME | tuplePattern
```

Allow a tuple wherever an ordinary value expression is accepted and a tuple type wherever a value type is expected, including an array element or a generic argument. Require at least two members and omit trailing commas. A single parenthesized expression remains grouping. Destructuring is a statement. Both assignment spellings work. A tuple index must be a nonnegative integer literal within the shape.

## Development extension · v0.7 generic records

```text
recordHead = "جوړ_کړه" NAME "[" typeParameter { comma typeParameter } "]"
typeParameter = NAME [ ":" traitName ]
recordType = NAME "[" type { comma type } "]"
recordValue = ( recordType | NAME ) "(" arguments ")"
```

Use the ordinary field suite and visibility markers. Use standalone functions for operations on a generic record. A bracketed list followed by a call selects type arguments. A direct call can omit the brackets when the [declared result supplies every type](spec-semantics.md#v07-development-expected-types). After a value, brackets still index the value. Import and qualify a public record in the same way as a public function.

## Development extension · v0.7 dictionary and set types

```text
dictionaryType = "قاموس" [ "[" scalar comma type "]" ]
setType = "ټولګه" "[" scalar "]"
```

Type parameters are also accepted in these positions and checked at specialization. Standard calls use the existing import and qualification syntax. An empty set needs an expected type. With no expected dictionary type, `قاموس.نوے()` selects the original text-to-integer dictionary.

## Development extension · v0.7 function values

```text
functionType = "کار" "(" [ valueType { comma valueType } ] ")" "->" resultType
```

A local name can be called using the ordinary argument syntax. Pass all arguments positionally when calling through a value. Use a standalone function name without parentheses to obtain its value. The contextual word `کار` in a type leaves existing identifiers with that spelling valid.

## Development extension · v0.7 closures

```text
closure = "کار" "(" NAME comma capture { comma capture } ")"
capture = "قرض" "(" NAME ")" | ( "نقل" | "انتقال" ) "(" expression ")"
```

The first name selects a standalone function. Each explicit capture fills one leading parameter. Call the resulting value with the remaining arguments. The form is contextual. A declared function or local named `کار` keeps its ordinary meaning.

## v0.7 development · nested and guarded arms

```ebnf
matchStatement = "وګوره" expression NL INDENT arm { arm } DEDENT
arm = casePattern [ "که" expression "نو" ] suite
casePattern = [ NAME "." ] NAME [ "(" [ payload { comma payload } ] ")" ]
payload = NAME | tuplePattern | nestedCase
tuplePattern = "(" payload comma payload { comma payload } ")"
nestedCase = NAME "." NAME [ "(" [ payload { comma payload } ] ")" ] | NAME "(" [ payload { comma payload } ] ")"
```

Inside a payload, a bare name always binds. Use `حالت.غيرحاضر` or `غيرحاضر()` to select a nested alternative without fields. In the outermost position the bare case name already selects an alternative. Both comma spellings work.
