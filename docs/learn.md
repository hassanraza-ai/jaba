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

**Can Hassan pass with 16 marks?** The pass mark is 18. Look at the default value of `اضافه` before you decide. Save this as `score.jaba` and run `jaba wachalawa score.jaba`.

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

<details>
<summary>Bonus round · Can you make the result 20 in two ways?</summary>
<p>Keep the default bonus and call <code>حساب(۱۸)</code>. Or keep Hassan's original mark and call <code>حساب(۱۶، ۴)</code>. The explicit second argument replaces the default.</p>
</details>

Ready for a different puzzle? [Decide whether a shop has enough pens](status.md#try-the-shopkeepers-puzzle).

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

## Give a traffic light a type

An enumeration gives a name to a set of alternatives. A structure stores the current color and a method reads it.

```jaba
انتخاب رنګ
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

څراغ(رنګ.سور).لارښوونه()
څراغ(رنګ.زېړ).لارښوونه()
څراغ(رنګ.شين).لارښوونه()
```

The three instructions mean stop, take care and go. Remove the green arm and check again. J2030 names the missing color. Put the arm back, then try the three calls in a different order.

## Carry data in one alternative

```jaba
انتخاب حالت
    حاضر(ليک، پوره شمېره)
    غيرحاضر

جوړ_کړه زده_کوونکی
    ښکاره نمبر: پوره شمېره
    حال: حالت

    کار_وکړه وښيه(خپل)
        وګوره خپل.حال
            حالت.غيرحاضر
                وليکه("غيرحاضر")
            حالت.حاضر(نوم، نمرې)
                وليکه("{نوم} — {نمرې}")

کس = زده_کوونکی(حال = حالت.حاضر("حسن"، 18)، نمبر = 7)
وليکه(کس.نمبر)
کس.وښيه()
زده_کوونکی(8، حالت.غيرحاضر).وښيه()
```

The present case carries a name and score. The absent case carries neither. The public number is readable from outside the structure. The method reads the private attendance field through `خپل`. Expect 7, then Hassan's score, then the absence message.

## Check for a missing name

An index of zero means the name came first. A missing value has its own branch.

```jaba
نومونه = ["حسن"، "عمر"]
وګوره ولټوه(نومونه، "حسن")
    شته(ځای)
        وليکه(ځای)
    نشته
        وليکه("نوم نشته")
```

Expect `0`. Try a name outside the list to print `نوم نشته`. Remove the absence branch to see J2030.

## Read a school register

In the directory where you run the program, create a UTF-8 file called `register.txt`. Enter a name on each line and include `حسن` on the second line. Run `jaba wachalawa examples/register.jaba` from the toolchain root. Expect `حسن — 1`. Change that name and try again. An empty file gives the same absence message. Rename the file and try once more. Now the read itself fails, and the program explains why.

The example uses `کوشش_وکړه` inside a function to return a failed read immediately. On success, it splits the text into lines and searches for a matching name. The outer match handles the read and the inner one handles the search.

For terminal input, run `jaba wachalawa examples/read.jaba`. Try typing a name, submitting an empty line or pressing Ctrl-D at an empty prompt in separate runs.

## Calculate a price

Jaba stores six digits after the decimal point. A price of 12.50 multiplied by three gives exactly 37.5. Dividing the total into seven shares requires a rounding decision.

```jaba
ټاکلے بيه: اعشاري شمېره = ۱۲.۵۰
ټول = بيه ضرب اعشاري_کړه(3)
وليکه(ټول)
وليکه(0.1 جمع 0.2)
وليکه(اعشاري_تقسيم(ټول، 7.0، 2، "نږدې"))
وليکه(ګرد_کړه(2.345، 2، "نږدې"))
وليکه(پوره_کړه(-2.9، "پرېکول"))
```

Expect 37.5, 0.3, 5.36, 2.34 and −2 on separate lines. In the fourth line of output, 2.345 lies exactly between 2.34 and 2.35. The final digit of 2.34 is even, so the tie goes to 2.34.

## Borrow, change and copy a name

A text value has one owner. Give a reader temporary access with `قرض`. If you need a second, independent value, use `نقل`. An exclusive reference lets you update the original. Finish using the reader before taking exclusive access.

```jaba
کار_وکړه واخلئ(مالک متن: ليک) -> ليک
    متن

بدلېدونکی نوم = "حسن"
مخکې = قرض(نوم)
خوندي = نقل(مخکې)
وليکه(مخکې)
بدلېدونکی سمون = حواله(نوم)
سمون = "عمر"
وليکه(نوم)
وروسته = واخلئ(انتقال(نوم))
وليکه(وروسته)
وليکه(خوندي)
```

The program prints حسن, عمر, عمر and حسن on separate lines. The final line still has the old name because the copy owns its text. The parameter marked `مالک` receives ownership. Reading `نوم` after the transfer would cause J3001.

Move the first print below the change to see J3006. Finish reading the reference before replacing the original to fix it. Integers, decimals, characters and Boolean values copy automatically.

## Give two types the same operation

A student and a teacher can both tell us their name. A trait (`خاصيت`) lists the operations we require. Each type supplies a method under `عملي_کړه`. The shared receiver `خپل` refers to the current value. Its name belongs to that value, so the method returns an independent copy.

```jaba
خاصيت پېژندنه
    کار_وکړه نوم(خپل) -> ليک

جوړ_کړه زده_کوونکی
    متن: ليک

جوړ_کړه استاد
    متن: ليک

عملي_کړه پېژندنه د زده_کوونکی
    کار_وکړه نوم(خپل) -> ليک
        نقل(خپل.متن)

عملي_کړه پېژندنه د استاد
    کار_وکړه نوم(خپل) -> ليک
        نقل(خپل.متن)

کار_وکړه سلام[T: پېژندنه](کس: T)
    نوم = کس.نوم()
    وليکه("سلام {نوم}")

سلام[زده_کوونکی](زده_کوونکی("حسن"))
سلام[استاد](استاد("عمر"))
```

Read `T: پېژندنه` as “any type T that implements پېژندنه”. The compiler builds one version of the greeting for each type. You should see `سلام حسن` and `سلام عمر`. Remove the teacher implementation and check again. J2046 identifies the unmet requirement and the call that needs it.

For a function with two independent type parameters, write `f[T, U]` at the declaration and `f[ليک, هو_نه]` at a call. Each call needs explicit types. Ordinary indexing such as `names[0]` still selects an element.

## Split a project into modules

Open `examples/school` in the source checkout or archive. Run `jaba wachalawa` there. A student can earn two extra points, up to a maximum of 20. You should see 18 and 20.

The first line of `src/حساب.jaba` is `ښکاره برخه حساب`. It declares the public module. Its helper `حد` knows the maximum score and stays private. The function `جمع` is marked `ښکاره` so other files can call it.

In `src/main.jaba`, the selective import `د حساب نه راوړه جمع په_نوم زياتول` gives that function the local name `زياتول`. Try replacing the file with the following equivalent program.

```text
راوړه حساب
وليکه(حساب.جمع(16، 2))
وليکه(حساب.جمع(19، 3))
```

Run `jaba وګوره` from the folder containing `jaba.toml`. Try `وليکه(حساب.حد())` to trigger J6018. The helper is private, so remove that line to restore the working example.

For a nested module such as `tools.bonus`, save the file at `src/tools/bonus.jaba`. Begin with `ښکاره برخه tools.bonus`. Import it using `راوړه tools.bonus په_نوم b` and call its public functions through `b`. Without a rename the last component, `bonus`, becomes the local name. Use imports at the beginning of a file. Keep statements that run in the project entry file.

## Work with classroom scores

Start with two scores, add another and arrange them in each direction. For an empty list, the two extrema return `نشته`. Handle that case even if you expect data.

```jaba
بدلېدونکی نمرې = [15، 12]
ورزيات_کړه(نمرې، 12)
ترتيب_کړه(نمرې)
وليکه(نمرې[0])
سرچپه_کړه(نمرې)
وليکه(نمرې[0])

وګوره وړوکے(نمرې)
    شته(نمره)
        وليکه(نمره)
    نشته
        وليکه("تش")

وګوره لوے(نمرې)
    شته(نمره)
        وليکه(نمره)
    نشته
        وليکه("تش")

وليکه(بدل_کړه("سلام حسن"، "حسن"، "عمر"))
```

The first four lines are 12, 15, 12 and 15. The last line greets عمر. The text replacement returns new text.

### Try a whole class

Save these rows in `scores.csv` in the folder where you will run the command.

```text
عمر,15
حسن,۱۲
مريم,١٢
غلط
عمر,17
```

Run `jaba wachalawa examples/report.jaba` from the source checkout. The report reads a simple two-column file. A name cannot contain a comma. If the file is unreadable, the program prints a notice and accepts lines from the terminal until EOF. On Linux, use Ctrl+D on a new line to end input.

The program identifies the bad row, keeps both entries for عمر and preserves the input order of the two equal scores. The final lines show the total and the median.

```text
غلطي 4
حسن 12
مريم 12
عمر 15
عمر 17
ټول 56
13.5
```
