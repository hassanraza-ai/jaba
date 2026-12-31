# Measuring Pashto text

In this folder, run `jaba wachalawa` with the v0.7 development compiler. The [program](src/main.jaba) works with one string, `بِ👩‍💻1۲٣`. Compare it with the [expected output](expected.txt).

| Part | UTF-8 bytes | Unicode scalar values | Grapheme clusters |
| --- | ---: | ---: | ---: |
| `بِ` | 4 | 2 | 1 |
| `👩‍💻` | 11 | 3 | 1 |
| `1۲٣` | 5 | 3 | 3 |
| Total | 20 | 8 | 5 |

The mark below the first letter is a separate scalar. A zero-width joiner sits between the two emoji components. Select the first grapheme to keep the letter and mark together. Select the first scalar to get the letter alone.

The last three lines deliberately print `غلطي`. The first range would cut a UTF-8 sequence, the next asks for a ninth scalar, and the last ends beyond the string even on a 32-bit platform. Try replacing the last end with 5 to return the complete text.
