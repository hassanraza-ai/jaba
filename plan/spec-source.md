# Source files and tokenization

[Specification](spec.md) · [Grammar](spec-grammar.md) · [Keyboard input](input.md)

**Agreed.** Use canonical Pashto keywords, UTF-8 files, indentation-based blocks and an IDE-independent toolchain. The [fourteen conventions](spec.md) apply.

## Files

The preview accepts a single `.jaba` file. The directory layout below applies to the subsequent project milestone with `jaba.toml`.

```text
salam/
    jaba.toml
    src/
        main.jaba
        حساب.jaba
    tests/
        حساب_test.jaba
```

Use `src/main.jaba` as the executable root and `src/lib.jaba` for a library root. Resolve a local module by its exact path segments below the source root. Report ambiguous paths and import cycles with all involved files. A private module stays private across package boundaries. Project entry paths and folder names have no effect on Pashto keyword spelling.

## Reading text

- Accept UTF-8, optionally with one initial byte order mark. Reject malformed input at the first invalid byte. Recognize LF and CRLF. Diagnose a lone CR. Preserve the original byte ranges for diagnostics.
- Tokenize in stored logical order. A terminal may display text right to left. It must never reverse operand order or reinterpret a comparison. Give one-based line and Unicode scalar columns for terminal locations and retain byte offsets for tools.
- Reject bidirectional formatting controls in code, including identifiers. Flag hidden controls in comments and strings with their code points. Keep quoted data intact. Report suspicious mixed-script names rather than silently replacing letters.
- Use Unicode XID_Start or underscore to begin a name and XID_Continue thereafter. Use NFC for name comparison and keyword lookup. Preserve the original source spelling in diagnostics. Keep distinct Pashto letters distinct. Allow both Latin and Pashto user names. Names are case-sensitive. Roman keyboard hints have no special meaning in a saved file.
- Built-ins are ordinary names. The six [Boolean words](keywords.md) and single-word control keywords are reserved. Recognize phrase components in context. For example, `برابر کړه` assigns a value while `سره برابر دے` compares it. Pin Unicode 16.0 identifier and normalization data. Reserve the six Boolean spellings and `که نو ګنې او يا نه بدلېدونکی ټاکلے کار_وکړه ښکاره پټ واپس ودرېږه دوام د تر منفي`. Other phrase components are contextual. Match maximal identifiers before testing keywords. In operator position an arithmetic word wins over a name. At expression start, `منفي` is unary minus. Use ASCII spaces or horizontal tabs between tokens, with spaces alone for indentation. Reject unrecognized characters outside literals and comments.

## Layout

1. Start with indentation level zero. Count leading ASCII spaces in logical order. Reject indentation tabs. Ignore blank and comment-only lines for block depth.
2. A block header takes a newline and a body exactly four spaces deeper. Emit INDENT before its first statement. A smaller indentation must match an enclosing level. Emit one DEDENT per closed block.
3. Emit NL after a complete logical line, including the last statement at end of file. Inside open parentheses and square brackets, suppress NL and layout changes. Reject semicolons outside literals and comments.
4. At end of file, close remaining blocks with DEDENT and emit EOF. Reject an empty required block. Point to its header and the first incorrectly aligned line.

## Comments, numbers and literals

- Outside literals, `#` starts a comment to the physical line end. A line beginning with `##` after indentation documents the next declaration at the same depth. Attach the text as metadata before removing comment lines. A blank line breaks attachment.
- NUMBER is one or more digits, optionally followed by an ASCII dot and one or more digits. Accept ASCII, Arabic-Indic and Eastern Arabic digits, one digit family per literal. Thus `18`, `١٨` and `۱۸` are equal. A sign is a separate operator. Recognize fractional tokens to report a preview feature error. Use the longest symbol match, including `**`, `>=`, `<=`, `==`, `!=` and `->`.
- A single-quoted CHAR contains one Unicode scalar or one escape. A double-quoted STRING may interpolate one identifier with no surrounding whitespace inside braces. Evaluate substitutions left to right. Double the braces to print them literally. Empty placeholders, unmatched braces and unknown names produce located errors.
- Allow escapes for a backslash, either quote, a newline (backslash plus n) and a tab (backslash plus t). Reject raw newlines inside either kind of literal. Report the opening quote when a closing quote is missing. No implicit interpolation or digit conversion takes place in plain text segments.
- Multiword operators consist of separate tokens on one logical line. The Arabic comma `،` and ASCII comma `,` are interchangeable separators.
