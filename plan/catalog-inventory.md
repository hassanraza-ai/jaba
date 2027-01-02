# Standard library inventory at e036103

This historical snapshot predates six additions. For current coverage see the [P4 inventory and host matrix](production/p4-results.md) and [all 173 signatures](spec-v1/library.md).

[Library plan](v0.10.md) · [Catalog source](https://github.com/hassanraza-ai/jaba/blob/e03610368be179976220338fe2e34a45412adad3/crates/catalog/src/lib.rs)

The catalog declares 167 operations in 31 modules. 113 return checked outcomes. Run `jaba kitabtoon` for signatures and Roman spellings. This snapshot counts catalog entries only. Built-ins, foreign calls and platform availability have separate contracts.

| Module | Entries | Checked | Member names |
| --- | ---: | ---: | --- |
| انځور | 8 | 8 | ستنې، کرښه، راپور، اندازه، رنګ، پرې_کړه، بدل_کړه، اوږدوالے |
| هندسه | 2 | 2 | واټن، ګډ |
| غږ | 7 | 7 | چوپ، وليکه، ولوله، ګډ_کړه، واوروه، ثبت_کړه، وسيله |
| کړکۍ | 2 | 2 | فورمه، پېښې |
| ازموينه | 10 | 8 | شمېره، ليک، قطارونه، غلطي، خاصيت، پوښۍ، پاک_کړه، ساعت، تېر_کړه، اصلي_وخت |
| ریکارډ | 2 | 1 | وليکه، تفصيل |
| شبکه | 4 | 4 | پته، پتې، TCP، UDP |
| URL | 3 | 3 | يوځاے_کړه، پوښتنه، قيمت |
| HTTP | 3 | 3 | راواخله، ولېږه، خدمت |
| WebSocket | 2 | 2 | ليک، بايټونه |
| JSON | 6 | 6 | قيمت، ليک، شمېره، سينګار_کړه، لړۍ، قطارونه |
| CSV | 3 | 3 | ولوله، سرليک، وليکه |
| بايټ | 6 | 6 | شپاړس، ولوله، واړوه، راواړوه، وليکه، شمېره |
| زېرمه | 4 | 4 | کم_کړه، خلاص_کړه، فهرست، ولوله |
| ډېټابېس | 3 | 3 | چلوه، درج_کړه، ولټوه |
| SQL | 2 | 1 | نسخه، بدلون |
| فايل | 9 | 9 | ولوله، وليکه، ورزيات_کړه، اندازه، فهرست، لنډمهاله، بدلون، پوښۍ، لرې_کړه |
| لار | 5 | 1 | يوځاے_کړه، برخې، سمه_کړه، وروستاړی، پروژه |
| نظام | 7 | 6 | نوم، چاپېريال، ارزښتونه، چلوه، وتل، پوښتنه، خبرتيا |
| TOML | 1 | 1 | قيمت |
| اختيارونه | 2 | 1 | ولوله، مرسته |
| UTF8 | 8 | 4 | بايټونه، وليکه، سم_دے، حرفونه، دوه_برخې، زېرمه، اوږدوالے، برخه_واخله |
| ليک | 10 | 4 | برخه_واخله، پيل، پای، يو_شان، پرتله، بڼه، پښتو_شمېرې، لوری، اعشاري_ولوله، د_حرفونو_برخه |
| حساب | 8 | 5 | لويه_جمع، لوے_ضرب، مطلق، جذر، لوګ، کوساين، ساين، پای |
| احصايه | 6 | 5 | اوسط، منځ، سلنه، توپير، روانه_مجموعه، تکرار |
| تصادفي | 3 | 2 | ګډ_کړه، شمېره، نمونه |
| وخت | 6 | 4 | نېټه، سيمه، ثانيې، تېر_وخت، اوس، موده |
| قاموس | 5 | 0 | نوے، راواخله، وساته، لرې_کړه، کيلۍ |
| ټولګه | 8 | 0 | نوے، ورزيات_کړه، لرې_کړه، ارزښتونه، شته، ګډ، شريک، فرق |
| کتار | 6 | 1 | ورزيات_کړه، اول، اخر، اول_لرې_کړه، اخر_لرې_کړه، لومړيتوب |
| لړۍ | 16 | 7 | برخه_واخله، ځاے، کېږده، لرې_کړه، نيم_لټون، شمېرې، جوړې، نښلوه، ډلې، واخله، واړوه، لږ_واړوه، چاڼ، ووېشه، راټول_کړه، په_ترتيب |

## First gaps to exercise

- B10.1. [System I/O](../crates/runtime/src/systems.rs) caps whole-file reads at 16 MiB. Direct writes truncate the destination. Test interrupted replacement and incremental reads before recommending either for persistent classroom records. Keep UTF-8 boundaries, mixed digits and time boundaries in the test matrix.
- B10.7. [Test helpers](../crates/runtime/src/quality.rs) already support assertions, a deterministic seed, temporary directories and a test clock. The existing CLI executes sorted source files in fresh processes. Extend selection and measurement without introducing dependencies for compiled programs.
- [Practice bridge](../crates/runtime/src/practice.rs). Only the four assertion operations from the quality module are exposed to browser practice. File access, test-process management and benchmark timing remain native. Keep native and browser checks separate.
