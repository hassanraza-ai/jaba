# زده کړه · A classroom score

<p dir="rtl" lang="ps">د حسن نمرې شپاړس دي. دوه نمرې ورسره جمع کوو. که نمرې اتلس يا زياتې شي، نوم او نمرې به ښکاره شي.</p>

## Give a value a name

```jaba
نوم = "حسن"
score = ۱۶
وليکه("{نوم} — {score}")
```

Read the first line as “store Hassan under the name نوم”. The braces look up each name. Expect `حسن — 16`. Try `16` or `١٦` for the same result. Keep one digit family per number.

## Make a decision

Save this as `score.jaba` and run `jaba wachalawa score.jaba`.

```jaba
## Add a bonus to a score.
کار_وکړه حساب(نمرې، اضافه = 2)
    نمرې جمع اضافه

نوم = "حسن"
ټول = حساب(۱۶)
که ټول 18 يا زيات دے نو
    وليکه("{نوم} — {ټول}")
ګنې
    وليکه("بیا کوشش وکړه")
```

The function `حساب` adds a bonus of two when the caller omits the second value. The last expression gives its result. The condition includes 18, so this prints `حسن — 18`. Replace `۱۶` with `۱۵` to get `بیا کوشش وکړه`. Each branch begins four spaces deeper than its header. Align `ګنې` with `که`.

## Work with a list

```jaba
نمرې = [12، 15، 12]
وليکه(اوږدوالے(نمرې))
وليکه(شمېر(نمرې، 12))
وليکه(مجموعه(نمرې))
```

Expect 3 items, 2 matches and a total of 39 on separate lines. Try `وليکه(نمرې[0])` to display the first mark.

## Skip a low mark

```jaba
بدلېدونکی ټول = 0
د هر نمره په [10، 15، 20] کښې
    که نمره < 15 نو
        دوام ورکړه
    ټول برابر کړه ټول جمع نمره
وليکه(ټول)
```

The running total must change, so mark it mutable. The loop skips 10 and adds 15 and 20. Expect 35. Change the condition to `نمره د 15 نه کم دے` and predict the result.

## Transfer ownership

```jaba
first = "حسن"
وليکه(first)
second = first
وليکه(second)
```

The first print reads the text. The assignment transfers ownership. Both lines print Hassan. Add `وليکه(first)` at the end to see [J3001](errors.md). The compiler arranges cleanup when the owner goes out of scope.
