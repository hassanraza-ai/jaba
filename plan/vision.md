# Jaba · ژبه

Jaba is a planned native programming language for people who speak Pakistani Pashto. A first success would be a learner typing on a standard English keyboard, reading a program in Pashto, and building a standalone executable using Pashto commands.

## Decisions so far

- Keep [development independent of any IDE](developer-tools.md). A plain text editor and the command-line toolchain must suffice.
- Compile programs to native executables.
- Use Pakistani Pashto vocabulary throughout the language and unified toolchain.
- Use ownership and compile-time analysis to manage memory automatically.
- Save source keywords in Pashto script. Support Roman Pashto typing through [interactive completion](input.md).
- Host comprehensive, easy-to-understand [Jaba documentation](documentation.md) on GitHub Pages.

## How to judge the design

| Goal | Question to test |
| --- | --- |
| Python-like readability | Can a new reader predict a short program's output and explain its control flow? |
| Rust-like safety | Does the compiler catch invalid ownership and borrowing before execution and explain the fix? |
| C-like speed | How do equivalent native programs compare on execution time and peak memory? |
| Go-like productivity | How quickly can a beginner create, build, test and correct a program with one tool? |

These are targets. No compiler or benchmark results exist yet. When goals conflict, preserve safety and make costs visible. For example, a compiler should explain a move error before suggesting an expensive copy.

## Planning conventions

Each topic records confirmed decisions, proposed designs and open questions separately. Examples illustrate choices under discussion. Review vocabulary with Pakistani Pashto speakers before treating it as language syntax.
