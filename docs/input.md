# په کيبورډ پښتو · Input and commands

<p dir="rtl" lang="ps">که په کيبورډ مو پښتو توري نشته، د انګرېزۍ په تورو لفظ وليکئ او بيا د Tab تڼۍ کېکاږئ. د خوندي کولو نه وړاندې خپل پروګرام وګورئ.</p>

## In the browser

Try the [score exercise](learn.md#make-a-decision) after your greeting. The same UTF-8 source works in an ordinary editor and the native CLI.

In the practice workspace, choose **New program**. Type `walika` and press Tab to insert `وليکه`. Type `("Jaba")` after it. Press **Run** to see `Jaba`. Use **Roman Pashto** to search the dictionary and insert a word by touch. In the editor, Tab completion leaves strings and comments alone. Use the dictionary button for an intentional insertion inside quotes. Press Escape to dismiss a suggestion, then Escape followed by Tab to leave the editor.

## Type with Latin letters in the terminal

Run `jaba walika salam.jaba` in a terminal. Use a fresh file. Type `walika` and press Tab. Type `("`, then `salam` and Tab, a space, `dunya` and Tab. Type `")` and press Enter. Look for `وليکه("سلام دنيا")`.

Enter `:preview` on a line by itself. Use `:save` and confirm with `yes` or `هو`. Open the file in an ordinary editor to see the accepted characters. The compiler treats Roman names like `walika` as ordinary names.

| Action | Key or line |
| --- | --- |
| Convert the word before the cursor, including inside quotes | Tab |
| Choose among matches | Digit 1 to 9 |
| Cancel or undo the last conversion immediately | Escape or Ctrl-Z |
| Move one Unicode scalar in storage order | Left or right arrow |
| Delete one scalar or clear the line | Backspace or Ctrl-U |
| Remove the last submitted line | `:undo` |
| List individual letters | `:letters` then type a code such as `letter0` and press Tab |
| Review stored order and Roman hints | `:tokens` |
| Discard the session | `:quit` or Ctrl-C |

A session appends to existing text. Use a plain editor for arbitrary changes. A bracketed paste stays literal. In terminals without bracketed paste, paste only trusted input. Terminal support for joined letters varies. The token view displays escaped characters and logical positions so you can check order even there.

## Words to try

| Hint | Pashto | English |
| --- | --- | --- |
| Kar_oka | کار_وکړه | function |
| wapas warka | واپس ورکړه | return |
| ka / no / gani | که / نو / ګنې | if / then / else |
| nom / hassan | نوم / حسن | name / Hassan |
| badledunkay | بدلېدونکی | mutable |
| ya / aw / na | يا / او / نه | or / and / not |
| walika / wlika | وليکه | print |
| jama / zarab | جمع / ضرب | add / multiply |

Press Tab after each word in a phrase. Try `digits16` for `۱۶` or `dash` for `—`. You can also complete a prefix from previously entered names. The dictionary ships in `share/jaba/words.txt`. The compiler checks which names are in scope.

## Terminal commands

| Pashto | Roman | Purpose |
| --- | --- | --- |
| `jaba مرسته` | `jaba mrasta` | help |
| `jaba وليکه x.jaba` | `jaba walika x.jaba` | compose |
| `jaba وګوره x.jaba` | `jaba wagora x.jaba` | check only |
| `jaba جوړ کړه x.jaba` | `jaba jor kra x.jaba` | build |
| `jaba وچلوه x.jaba` | `jaba wachalawa x.jaba` | build and run |

Quote paths containing spaces. Use `--release` on a build or run for optimization. Use `-o app` on a build to choose the output. Keep the hidden `.app.jaba-build` checksum file beside it. Pick another name if the executable has changed or its checksum is missing.
