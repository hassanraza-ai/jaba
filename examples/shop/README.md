# د دوکان حساب

په دې سبق کښې د قلمونو او کتابونو حساب ساتو. په شروع کښې په دوکان کښې هېڅ مال نشته. په هره کرښه باندې کار، د څيز نوم او شمېر وليکه. د نوي مال دپاره «راغلل» او د خرڅ شوي مال دپاره «خرڅ» وليکه.

```text
راغلل، قلم، ۱۲
خرڅ، قلم، ۳
```

نهه قلمونه پاتې شول. که لس قلمونه خرڅ کړې، پروګرام به غلطي وښيي او بيا به هم نهه قلمونه پاتې وي. د هر څيز حد لس لکه دے. د حساب د بيا کتلو دپاره خپلې کرښې په فايل کښې وساته.

## Try the example offline

Use a private working copy of this directory and a matching development kit. From a POSIX shell run

```sh
jaba taza_ka --offline
jaba wagora --offline --locked
jaba wachalawa --offline --locked < day.txt
```

Compare [the output](expected.txt) and [the program](src/main.jaba). The [sample day](day.txt) rejects one sale and closes with nine pens and two books. Try changing the rejected quantity from five to two in a copy. Predict the final stock before running again.

Use one digit family per number. The program accepts either comma and trims spaces. Every run starts at zero. The input file is the record of the day. The example reads standard input and prints a balance after each entry and again at EOF. It has no persistent database or payment processing.
