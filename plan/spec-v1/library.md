# Standard calls · v1 draft 1

[Rule B01](README.md#b01) · [Reference](../../docs/reference.md) · [Signature checks](../../tests/matrix.py)

Every row is subject to B01. Bracketed results use the catalog's internal type notation. Checked means نتيجه, Maybe means امکان. Ampersands inside these wrappers describe the catalog representation. Ints and Texts are arrays. Item, key, value and callback types come from the corresponding collection. Shared calls can run in practice. Virtual calls use browser data. Native calls require a host and sometimes an optional provider.

| Call | Roman | Arguments | Result | Host |
| --- | --- | --- | --- | --- |
| `انځور.ستنې` | `stane` | Text, Texts, Ints, Text | Checked(&Bool) | native |
| `انځور.کرښه` | `karkha` | Text, Texts, Ints, Text | Checked(&Bool) | native |
| `انځور.راپور` | `rapor` | Texts, Ints | Checked(&Text) | native |
| `انځور.اندازه` | `andaza` | Text | Checked(&Ints) | native |
| `انځور.رنګ` | `rang` | Text, Int, Int | Checked(&Ints) | native |
| `انځور.پرې_کړه` | `pre_ka` | Text, Text, Ints | Checked(&Bool) | native |
| `انځور.بدل_کړه` | `badal_ka` | Text, Text, Int, Int | Checked(&Bool) | native |
| `انځور.اوږدوالے` | `ogdwalay` | Text, Int, Int | Checked(&Ints) | native |
| `هندسه.واټن` | `watan` | Ints, Ints | Checked(&Decimal) | native |
| `هندسه.ګډ` | `gad` | Ints, Ints | Checked(&Bool) | native |
| `غږ.چوپ` | `choop` | Int | Checked(&Ints) | native |
| `غږ.وليکه` | `walika` | Text, Ints, Int | Checked(&Int) | native |
| `غږ.ولوله` | `walola` | Text | Checked(&Ints) | native |
| `غږ.ګډ_کړه` | `gad_ka` | Ints, Ints | Checked(&Ints) | native |
| `غږ.واوروه` | `waorawa` | Ints, Int | Checked(&Int) | native |
| `غږ.ثبت_کړه` | `sabt_ka` | Int, Int | Checked(&Ints) | native |
| `کړکۍ.فورمه` | `forma` | Text, Text, Texts, Int | Checked(&Text) | native |
| `کړکۍ.پېښې` | `pekhe` | Text, Text, Texts, Int | Checked(&Texts) | native |
| `غږ.وسيله` | `waseela` | — | Checked(&Texts) | native |
| `ازموينه.شمېره` | `shmera` | Int, Int | Checked(&Bool) | shared |
| `ازموينه.ليک` | `leek` | Text, Text | Checked(&Bool) | shared |
| `ازموينه.قطارونه` | `qatarona` | Ints, Ints | Checked(&Bool) | shared |
| `ازموينه.غلطي` | `ghalti` | Text, Text | Checked(&Bool) | shared |
| `ازموينه.خاصيت` | `khasiyat` | Int, Int, Predicate | Checked(&Bool) | native |
| `ازموينه.پوښۍ` | `poshai` | — | Checked(&Text) | native |
| `ازموينه.پاک_کړه` | `paak_ka` | Text | Checked(&Bool) | native |
| `ازموينه.ساعت` | `saat` | Int | Int | native |
| `ازموينه.تېر_کړه` | `ter_ka` | Int | Checked(&Int) | native |
| `ازموينه.اصلي_وخت` | `asli_wakht` | — | Int | native |
| `ریکارډ.وليکه` | `walika` | Int, Int, Text, Bool | Checked(&Bool) | native |
| `ریکارډ.تفصيل` | `tafseel` | Text, Text | Text | native |
| `شبکه.پته` | `pata` | Text | Checked(&Text) | native |
| `شبکه.پتې` | `pate` | Text | Checked(&Texts) | native |
| `شبکه.TCP` | `tcp` | Text, Text, Int, Int | Checked(&Text) | native |
| `شبکه.UDP` | `udp` | Text, Text, Int, Int | Checked(&Text) | native |
| `URL.يوځاے_کړه` | `yozay_ka` | Text, Text | Checked(&Text) | native |
| `URL.پوښتنه` | `pokhtana` | Text, Text, Text | Checked(&Text) | native |
| `URL.قيمت` | `qeemat` | Text, Text | Checked(&Maybe(&Text)) | native |
| `HTTP.راواخله` | `rawakhla` | Text, Texts, Int, Int | Checked(&Texts) | native |
| `HTTP.ولېږه` | `walega` | Text, Text, Int, Int | Checked(&Texts) | native |
| `HTTP.خدمت` | `khidmat` | Text, Text, Text, Int | Checked(&Int) | native |
| `WebSocket.ليک` | `leek` | Text, Text, Int, Int | Checked(&Texts) | native |
| `WebSocket.بايټونه` | `byteona` | Text, Ints, Int, Int | Checked(&Ints) | native |
| `JSON.قيمت` | `qeemat` | Text, Text | Checked(&Text) | shared |
| `JSON.ليک` | `leek` | Text, Text | Checked(&Text) | shared |
| `JSON.شمېره` | `shmera` | Text, Text | Checked(&Int) | shared |
| `JSON.سينګار_کړه` | `singar_ka` | Text | Checked(&Text) | shared |
| `JSON.لړۍ` | `larai` | Texts | Checked(&Text) | shared |
| `JSON.قطارونه` | `qatarona` | Text, Int | Checked(&Texts) | shared |
| `CSV.ولوله` | `walola` | Text, Text | Checked(&Texts) | shared |
| `CSV.سرليک` | `sarleek` | Text, Text | Checked(&Texts) | shared |
| `CSV.وليکه` | `walika` | Texts, Text | Checked(&Text) | shared |
| `بايټ.شپاړس` | `shparras` | Ints | Checked(&Text) | shared |
| `بايټ.ولوله` | `walola` | Text | Checked(&Ints) | shared |
| `بايټ.واړوه` | `warawa` | Ints | Checked(&Text) | shared |
| `بايټ.راواړوه` | `rawarawa` | Text | Checked(&Ints) | shared |
| `بايټ.وليکه` | `walika` | Int, Int, Bool | Checked(&Ints) | shared |
| `بايټ.شمېره` | `shmera` | Ints, Int, Int, Bool | Checked(&Int) | shared |
| `زېرمه.کم_کړه` | `kam_ka` | Ints | Checked(&Ints) | shared |
| `زېرمه.خلاص_کړه` | `khlas_ka` | Ints, Int | Checked(&Ints) | shared |
| `زېرمه.فهرست` | `fehrist` | Text, Int | Checked(&Texts) | native |
| `زېرمه.ولوله` | `walola` | Text, Text, Int | Checked(&Ints) | native |
| `ډېټابېس.چلوه` | `chalawa` | Text, Text, Text | Checked(&Int) | native |
| `ډېټابېس.درج_کړه` | `daraj_ka` | Text, Text, Texts | Checked(&Int) | native |
| `ډېټابېس.ولټوه` | `walatawa` | Text, Text, Text, Int | Checked(&Texts) | native |
| `SQL.نسخه` | `nuskha` | — | Text | native |
| `SQL.بدلون` | `badloon` | Text, Int, Texts | Checked(&Bool) | native |
| `فايل.ولوله` | `walola` | Text | Checked(&Text) | virtual |
| `فايل.وليکه` | `walika` | Text, Text | Checked(&Int) | virtual |
| `فايل.ورزيات_کړه` | `warzyaat_ka` | Text, Text | Checked(&Int) | virtual |
| `فايل.اندازه` | `andaza` | Text | Checked(&Int) | virtual |
| `فايل.فهرست` | `fehrist` | Text | Checked(&Texts) | virtual |
| `فايل.لنډمهاله` | `landmahala` | Text | Checked(&Text) | native |
| `فايل.بدلون` | `badloon` | Text, Int | Checked(&Bool) | native |
| `فايل.پوښۍ` | `poshai` | Text | Checked(&Bool) | native |
| `فايل.لرې_کړه` | `lare_ka` | Text | Checked(&Bool) | virtual |
| `لار.يوځاے_کړه` | `yawzay_ka` | Text, Text | Text | shared |
| `لار.برخې` | `barkhe` | Text | Texts | shared |
| `لار.سمه_کړه` | `sama_ka` | Text | Text | shared |
| `لار.وروستاړی` | `wrostaray` | Text | Text | shared |
| `لار.پروژه` | `proja` | Text | Checked(&Text) | native |
| `نظام.نوم` | `nom` | — | Text | virtual |
| `نظام.چاپېريال` | `chaperyal` | Text | Checked(&Maybe(&Text)) | native |
| `نظام.ارزښتونه` | `arzakhtona` | — | Checked(&Texts) | virtual |
| `نظام.چلوه` | `chalawa` | Text, Texts, Text, Int | Checked(&Texts) | native |
| `نظام.وتل` | `watal` | Int | Checked(&Bool) | native |
| `نظام.پوښتنه` | `pokhtana` | Text | Checked(&Maybe(&Text)) | virtual |
| `نظام.خبرتيا` | `khabartya` | Text | Checked(&Bool) | native |
| `TOML.قيمت` | `qeemat` | Text, Text | Checked(&Text) | shared |
| `اختيارونه.ولوله` | `walola` | Texts, Texts | Checked(&Texts) | shared |
| `اختيارونه.مرسته` | `mrasta` | Text, Texts | Text | shared |
| `UTF8.بايټونه` | `byteona` | Text | Ints | shared |
| `UTF8.وليکه` | `walika` | Ints | Checked(&Text) | shared |
| `UTF8.سم_دے` | `sam_day` | Ints | Bool | shared |
| `UTF8.حرفونه` | `harfoona` | Text | Int | shared |
| `ليک.برخه_واخله` | `barkha_wakhla` | Text, Int, Int | Checked(&Text) | shared |
| `ليک.پيل` | `pail` | Text, Text | Bool | shared |
| `ليک.پای` | `pai` | Text, Text | Bool | shared |
| `ليک.يو_شان` | `yaw_shan` | Text | Text | shared |
| `ليک.پرتله` | `partala` | Text, Text | Int | shared |
| `ليک.بڼه` | `bana` | Text, Text | Checked(&Maybe(&Texts)) | shared |
| `ليک.پښتو_شمېرې` | `pashto_shmere` | Text | Text | shared |
| `ليک.لوری` | `loray` | Text | Text | shared |
| `ليک.اعشاري_ولوله` | `ashari_walola` | Text | Checked(&Decimal) | shared |
| `حساب.لويه_جمع` | `loya_jama` | Text, Text | Checked(&Text) | shared |
| `حساب.لوے_ضرب` | `loy_zarab` | Text, Text | Checked(&Text) | shared |
| `حساب.مطلق` | `mutlaq` | Int | Checked(&Int) | shared |
| `حساب.جذر` | `jazar` | Decimal | Checked(&Decimal) | shared |
| `حساب.لوګ` | `log` | Decimal | Checked(&Decimal) | shared |
| `حساب.کوساين` | `cosine` | Decimal | Decimal | shared |
| `حساب.ساين` | `sine` | Decimal | Decimal | shared |
| `حساب.پای` | `pai` | — | Decimal | shared |
| `احصايه.اوسط` | `awsat` | Ints | Checked(&Decimal) | shared |
| `احصايه.منځ` | `manz` | Ints | Checked(&Decimal) | shared |
| `احصايه.سلنه` | `salana` | Ints, Int | Checked(&Decimal) | shared |
| `احصايه.توپير` | `topir` | Ints | Checked(&Decimal) | shared |
| `احصايه.روانه_مجموعه` | `rawana_majmoa` | Ints | Checked(&Ints) | shared |
| `احصايه.تکرار` | `takrar` | Ints | Ints | shared |
| `تصادفي.ګډ_کړه` | `gad_ka` | Ints, Int | Ints | shared |
| `تصادفي.شمېره` | `shmera` | Int, Int | Checked(&Int) | shared |
| `تصادفي.نمونه` | `namuna` | Ints, Int, Int | Checked(&Ints) | shared |
| `وخت.نېټه` | `neta` | Text | Checked(&Text) | shared |
| `وخت.سيمه` | `seema` | Int, Text | Checked(&Text) | shared |
| `وخت.ثانيې` | `sanye` | Text | Checked(&Int) | shared |
| `وخت.تېر_وخت` | `ter_wakht` | — | Int | native |
| `وخت.اوس` | `os` | — | Int | native |
| `وخت.موده` | `muda` | Int, Int | Checked(&Int) | shared |
| `UTF8.دوه_برخې` | `dwa_barkhe` | Ints, Ints | Checked(&Text) | shared |
| `UTF8.زېرمه` | `zerma` | Ints, Int, Int | Checked(&Ints) | shared |
| `قاموس.نوے` | `naway` | — | Dictionary | shared |
| `قاموس.راواخله` | `rawakhla` | Dictionary, MapKey | Maybe(&MapValue) | shared |
| `قاموس.وساته` | `wasata` | Dictionary, MapKey, MapValue | Dictionary | shared |
| `قاموس.لرې_کړه` | `lare_ka` | Dictionary, MapKey | Dictionary | shared |
| `قاموس.کيلۍ` | `kilai` | Dictionary | MapKeys | shared |
| `ټولګه.نوے` | `naway` | — | SetOf | shared |
| `ټولګه.ورزيات_کړه` | `warzyaat_ka` | SetOf, Item | SetOf | shared |
| `ټولګه.لرې_کړه` | `lare_ka` | SetOf, Item | SetOf | shared |
| `ټولګه.ارزښتونه` | `arzakhtona` | SetOf | Items | shared |
| `ټولګه.شته` | `shta` | SetOf, Item | Bool | shared |
| `ټولګه.ګډ` | `gad` | SetOf, SetOf | SetOf | shared |
| `ټولګه.شريک` | `shareek` | SetOf, SetOf | SetOf | shared |
| `ټولګه.فرق` | `farq` | SetOf, SetOf | SetOf | shared |
| `کتار.ورزيات_کړه` | `warzyaat_ka` | Ints, Int, Int | Checked(&Ints) | shared |
| `کتار.اول` | `awal` | Ints | Maybe(&Int) | shared |
| `کتار.اخر` | `akhar` | Ints | Maybe(&Int) | shared |
| `کتار.اول_لرې_کړه` | `awal_lare_ka` | Ints | Maybe(&Ints) | shared |
| `کتار.اخر_لرې_کړه` | `akhar_lare_ka` | Ints | Maybe(&Ints) | shared |
| `کتار.لومړيتوب` | `lumritob` | Ints | Maybe(&Ints) | shared |
| `لړۍ.برخه_واخله` | `barkha_wakhla` | Ints, Int, Int | Checked(&Ints) | shared |
| `لړۍ.ځاے` | `zay` | Ints, Int | Checked(&Ints) | shared |
| `لړۍ.کېږده` | `kegda` | Ints, Int, Int | Checked(&Ints) | shared |
| `لړۍ.لرې_کړه` | `lare_ka` | Ints, Int | Checked(&Ints) | shared |
| `لړۍ.نيم_لټون` | `nim_latun` | Ints, Int | Checked(&Maybe(&Int)) | shared |
| `لړۍ.شمېرې` | `shmere` | Ints | Ints | shared |
| `لړۍ.جوړې` | `jore` | Ints, Ints | Ints | shared |
| `لړۍ.نښلوه` | `nakhlawa` | Ints, Ints | Ints | shared |
| `لړۍ.ډلې` | `dale` | Ints | Ints | shared |
| `لړۍ.واخله` | `wakhla` | Ints, Int | Checked(&Ints) | shared |
| `لړۍ.واړوه` | `warawa` | Ints, Unary | Ints | shared |
| `لړۍ.لږ_واړوه` | `lag_warawa` | Ints, Int, Unary | Checked(&Ints) | shared |
| `لړۍ.چاڼ` | `chaan` | Ints, Predicate | Ints | shared |
| `لړۍ.ووېشه` | `wawesha` | Ints, Predicate | Ints | shared |
| `لړۍ.راټول_کړه` | `ratol_ka` | Ints, Int, Binary | Int | shared |
| `لړۍ.په_ترتيب` | `pa_tarteeb` | Ints, CompareFn | Ints | shared |
| `UTF8.اوږدوالے` | `ogdwalay` | Text | Int | shared |
| `UTF8.برخه_واخله` | `barkha_wakhla` | Text, Int, Int | Checked(&Text) | shared |
| `ليک.د_حرفونو_برخه` | `da_harfoono_barkha` | Text, Int, Int | Checked(&Text) | shared |
| `فايل.بدل_کړه` | `badal_ka` | Text, Text | Checked(&Int) | native |
| `فايل.برخه_واخله` | `barkha_wakhla` | Text, Int, Int | Checked(&Text) | native |
| `وخت.ورزيات_کړه` | `warzyaat_ka` | Text, Int | Checked(&Text) | shared |
| `ليک.شمېرې` | `shmere` | Text | Text | shared |
| `لار.ورزيات_کړه` | `warzyaat_ka` | Text, Text | Checked(&Text) | shared |
| `HTTP.پتې` | `pate` | Text, Texts, Texts, Int | Checked(&Int) | native |
