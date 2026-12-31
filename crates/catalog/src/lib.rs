//! Shared source of standard module names, signatures and runtime operation IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Int,
    Decimal,
    Text,
    Bool,
    Ints,
    Texts,
    Decimals,
    Dictionary,
    MapKey,
    MapValue,
    MapKeys,
    SetOf,
    Item,
    Items,
    Unary,
    Predicate,
    Binary,
    CompareFn,
    Maybe(&'static Shape),
    Checked(&'static Shape),
}
use Shape::*;
pub struct Entry {
    pub op: Operation,
    pub module: &'static str,
    pub name: &'static str,
    pub roman: &'static str,
    pub args: &'static [Shape],
    pub result: Shape,
}
macro_rules! catalog{
 ($($op:ident $module:literal $name:literal $roman:literal [$($arg:expr),*] $result:expr;)+)=>{
    #[derive(Clone,Copy,Debug,Eq,PartialEq)]
    pub enum Operation{$($op),+}
    pub static ENTRIES:&[Entry]=&[$(Entry{op:Operation::$op,module:$module,name:$name,roman:$roman,args:&[$($arg),*],result:$result}),+];
 }
}
catalog! {
    Bars "انځور" "ستنې" "stane" [Text,Texts,Ints,Text] Checked(&Bool);
    Lines "انځور" "کرښه" "karkha" [Text,Texts,Ints,Text] Checked(&Bool);
    Report "انځور" "راپور" "rapor" [Texts,Ints] Checked(&Text);
    ImageSize "انځور" "اندازه" "andaza" [Text] Checked(&Ints);
    Pixel "انځور" "رنګ" "rang" [Text,Int,Int] Checked(&Ints);
    Crop "انځور" "پرې_کړه" "pre_ka" [Text,Text,Ints] Checked(&Bool);
    Resize "انځور" "بدل_کړه" "badal_ka" [Text,Text,Int,Int] Checked(&Bool);
    Measure "انځور" "اوږدوالے" "ogdwalay" [Text,Int,Int] Checked(&Ints);
    Distance "هندسه" "واټن" "watan" [Ints,Ints] Checked(&Decimal);
    Intersection "هندسه" "ګډ" "gad" [Ints,Ints] Checked(&Bool);
    Silence "غږ" "چوپ" "choop" [Int] Checked(&Ints);
    WavWrite "غږ" "وليکه" "walika" [Text,Ints,Int] Checked(&Int);
    WavRead "غږ" "ولوله" "walola" [Text] Checked(&Ints);
    Mix "غږ" "ګډ_کړه" "gad_ka" [Ints,Ints] Checked(&Ints);
    Play "غږ" "واوروه" "waorawa" [Ints,Int] Checked(&Int);
    RecordSound "غږ" "ثبت_کړه" "sabt_ka" [Int,Int] Checked(&Ints);
    Form "کړکۍ" "فورمه" "forma" [Text,Text,Texts,Int] Checked(&Text);
    Events "کړکۍ" "پېښې" "pekhe" [Text,Text,Texts,Int] Checked(&Texts);
    Device "غږ" "وسيله" "waseela" [] Checked(&Texts);
    AssertNum "ازموينه" "شمېره" "shmera" [Int,Int] Checked(&Bool);
    AssertText "ازموينه" "ليک" "leek" [Text,Text] Checked(&Bool);
    AssertRows "ازموينه" "قطارونه" "qatarona" [Ints,Ints] Checked(&Bool);
    AssertError "ازموينه" "غلطي" "ghalti" [Text,Text] Checked(&Bool);
    Property "ازموينه" "خاصيت" "khasiyat" [Int,Int,Predicate] Checked(&Bool);
    TempDir "ازموينه" "پوښۍ" "poshai" [] Checked(&Text);
    EndTemp "ازموينه" "پاک_کړه" "paak_ka" [Text] Checked(&Bool);
    Freeze "ازموينه" "ساعت" "saat" [Int] Int;
    Tick "ازموينه" "تېر_کړه" "ter_ka" [Int] Checked(&Int);
    Restore "ازموينه" "اصلي_وخت" "asli_wakht" [] Int;
    Event "ریکارډ" "وليکه" "walika" [Int,Int,Text,Bool] Checked(&Bool);
    Context "ریکارډ" "تفصيل" "tafseel" [Text,Text] Text;
    Address "شبکه" "پته" "pata" [Text] Checked(&Text);
    Resolve "شبکه" "پتې" "pate" [Text] Checked(&Texts);
    Tcp "شبکه" "TCP" "tcp" [Text,Text,Int,Int] Checked(&Text);
    Udp "شبکه" "UDP" "udp" [Text,Text,Int,Int] Checked(&Text);
    UrlJoin "URL" "يوځاے_کړه" "yozay_ka" [Text,Text] Checked(&Text);
    UrlAdd "URL" "پوښتنه" "pokhtana" [Text,Text,Text] Checked(&Text);
    UrlRead "URL" "قيمت" "qeemat" [Text,Text] Checked(&Maybe(&Text));
    HttpGet "HTTP" "راواخله" "rawakhla" [Text,Texts,Int,Int] Checked(&Texts);
    HttpPost "HTTP" "ولېږه" "walega" [Text,Text,Int,Int] Checked(&Texts);
    Serve "HTTP" "خدمت" "khidmat" [Text,Text,Text,Int] Checked(&Int);
    WsText "WebSocket" "ليک" "leek" [Text,Text,Int,Int] Checked(&Texts);
    WsBinary "WebSocket" "بايټونه" "byteona" [Text,Ints,Int,Int] Checked(&Ints);
    JsonGet "JSON" "قيمت" "qeemat" [Text,Text] Checked(&Text);
    JsonText "JSON" "ليک" "leek" [Text,Text] Checked(&Text);
    JsonInt "JSON" "شمېره" "shmera" [Text,Text] Checked(&Int);
    JsonPretty "JSON" "سينګار_کړه" "singar_ka" [Text] Checked(&Text);
    JsonArray "JSON" "لړۍ" "larai" [Texts] Checked(&Text);
    JsonStream "JSON" "قطارونه" "qatarona" [Text,Int] Checked(&Texts);
    CsvRead "CSV" "ولوله" "walola" [Text,Text] Checked(&Texts);
    CsvObjects "CSV" "سرليک" "sarleek" [Text,Text] Checked(&Texts);
    CsvWrite "CSV" "وليکه" "walika" [Texts,Text] Checked(&Text);
    Hex "بايټ" "شپاړس" "shparras" [Ints] Checked(&Text);
    Unhex "بايټ" "ولوله" "walola" [Text] Checked(&Ints);
    B64 "بايټ" "واړوه" "warawa" [Ints] Checked(&Text);
    Un64 "بايټ" "راواړوه" "rawarawa" [Text] Checked(&Ints);
    WriteInt "بايټ" "وليکه" "walika" [Int,Int,Bool] Checked(&Ints);
    ReadInt "بايټ" "شمېره" "shmera" [Ints,Int,Int,Bool] Checked(&Int);
    Compress "زېرمه" "کم_کړه" "kam_ka" [Ints] Checked(&Ints);
    Decompress "زېرمه" "خلاص_کړه" "khlas_ka" [Ints,Int] Checked(&Ints);
    TarList "زېرمه" "فهرست" "fehrist" [Text,Int] Checked(&Texts);
    TarRead "زېرمه" "ولوله" "walola" [Text,Text,Int] Checked(&Ints);
    SqlExec "ډېټابېس" "چلوه" "chalawa" [Text,Text,Text] Checked(&Int);
    SqlBatch "ډېټابېس" "درج_کړه" "daraj_ka" [Text,Text,Texts] Checked(&Int);
    SqlQuery "ډېټابېس" "ولټوه" "walatawa" [Text,Text,Text,Int] Checked(&Texts);
    SqlVersion "SQL" "نسخه" "nuskha" [] Text;
    SqlMigrate "SQL" "بدلون" "badloon" [Text,Int,Texts] Checked(&Bool);
    FileRead "فايل" "ولوله" "walola" [Text] Checked(&Text);
    FileWrite "فايل" "وليکه" "walika" [Text,Text] Checked(&Int);
    FileAppend "فايل" "ورزيات_کړه" "warzyaat_ka" [Text,Text] Checked(&Int);
    FileSize "فايل" "اندازه" "andaza" [Text] Checked(&Int);
    FileList "فايل" "فهرست" "fehrist" [Text] Checked(&Texts);
    FileTemp "فايل" "لنډمهاله" "landmahala" [Text] Checked(&Text);
    FileWatch "فايل" "بدلون" "badloon" [Text,Int] Checked(&Bool);
    Directory "فايل" "پوښۍ" "poshai" [Text] Checked(&Bool);
    FileRemove "فايل" "لرې_کړه" "lare_ka" [Text] Checked(&Bool);
    PathJoin "لار" "يوځاے_کړه" "yawzay_ka" [Text,Text] Text;
    PathParts "لار" "برخې" "barkhe" [Text] Texts;
    PathNormal "لار" "سمه_کړه" "sama_ka" [Text] Text;
    PathExt "لار" "وروستاړی" "wrostaray" [Text] Text;
    PathRoot "لار" "پروژه" "proja" [Text] Checked(&Text);
    Platform "نظام" "نوم" "nom" [] Text;
    Env "نظام" "چاپېريال" "chaperyal" [Text] Checked(&Maybe(&Text));
    Args "نظام" "ارزښتونه" "arzakhtona" [] Checked(&Texts);
    Process "نظام" "چلوه" "chalawa" [Text,Texts,Text,Int] Checked(&Texts);
    Exit "نظام" "وتل" "watal" [Int] Checked(&Bool);
    Prompt "نظام" "پوښتنه" "pokhtana" [Text] Checked(&Maybe(&Text));
    Stderr "نظام" "خبرتيا" "khabartya" [Text] Checked(&Bool);
    Setting "TOML" "قيمت" "qeemat" [Text,Text] Checked(&Text);
    Flags "اختيارونه" "ولوله" "walola" [Texts,Texts] Checked(&Texts);
    Help "اختيارونه" "مرسته" "mrasta" [Text,Texts] Text;
    Bytes "UTF8" "بايټونه" "byteona" [Text] Ints;
    Decode "UTF8" "وليکه" "walika" [Ints] Checked(&Text);
    Valid "UTF8" "سم_دے" "sam_day" [Ints] Bool;
    Codepoints "UTF8" "حرفونه" "harfoona" [Text] Int;
    Slice "ليک" "برخه_واخله" "barkha_wakhla" [Text,Int,Int] Checked(&Text);
    Starts "ليک" "پيل" "pail" [Text,Text] Bool;
    Ends "ليک" "پای" "pai" [Text,Text] Bool;
    Normalize "ليک" "يو_شان" "yaw_shan" [Text] Text;
    Compare "ليک" "پرتله" "partala" [Text,Text] Int;
    Match "ليک" "بڼه" "bana" [Text,Text] Checked(&Maybe(&Texts));
    LocalDigits "ليک" "پښتو_شمېرې" "pashto_shmere" [Text] Text;
    Isolate "ليک" "لوری" "loray" [Text] Text;
    ParseDecimal "ليک" "اعشاري_ولوله" "ashari_walola" [Text] Checked(&Decimal);
    BigAdd "حساب" "لويه_جمع" "loya_jama" [Text,Text] Checked(&Text);
    BigMultiply "حساب" "لوے_ضرب" "loy_zarab" [Text,Text] Checked(&Text);
    Absolute "حساب" "مطلق" "mutlaq" [Int] Checked(&Int);
    Root "حساب" "جذر" "jazar" [Decimal] Checked(&Decimal);
    Log "حساب" "لوګ" "log" [Decimal] Checked(&Decimal);
    Cos "حساب" "کوساين" "cosine" [Decimal] Decimal;
    Sin "حساب" "ساين" "sine" [Decimal] Decimal;
    Pi "حساب" "پای" "pai" [] Decimal;
    Mean "احصايه" "اوسط" "awsat" [Ints] Checked(&Decimal);
    Median "احصايه" "منځ" "manz" [Ints] Checked(&Decimal);
    Quantile "احصايه" "سلنه" "salana" [Ints,Int] Checked(&Decimal);
    Variance "احصايه" "توپير" "topir" [Ints] Checked(&Decimal);
    Running "احصايه" "روانه_مجموعه" "rawana_majmoa" [Ints] Checked(&Ints);
    Frequencies "احصايه" "تکرار" "takrar" [Ints] Ints;
    Shuffle "تصادفي" "ګډ_کړه" "gad_ka" [Ints,Int] Ints;
    Draw "تصادفي" "شمېره" "shmera" [Int,Int] Checked(&Int);
    Sample "تصادفي" "نمونه" "namuna" [Ints,Int,Int] Checked(&Ints);
    Date "وخت" "نېټه" "neta" [Text] Checked(&Text);
    Zone "وخت" "سيمه" "seema" [Int,Text] Checked(&Text);
    Instant "وخت" "ثانيې" "sanye" [Text] Checked(&Int);
    Elapsed "وخت" "تېر_وخت" "ter_wakht" [] Int;
    Now "وخت" "اوس" "os" [] Int;
    Duration "وخت" "موده" "muda" [Int,Int] Checked(&Int);
    DecodeParts "UTF8" "دوه_برخې" "dwa_barkhe" [Ints,Ints] Checked(&Text);
    Buffer "UTF8" "زېرمه" "zerma" [Ints,Int,Int] Checked(&Ints);
    DictNew "قاموس" "نوے" "naway" [] Dictionary;
    DictGet "قاموس" "راواخله" "rawakhla" [Dictionary,MapKey] Maybe(&MapValue);
    DictPut "قاموس" "وساته" "wasata" [Dictionary,MapKey,MapValue] Dictionary;
    DictRemove "قاموس" "لرې_کړه" "lare_ka" [Dictionary,MapKey] Dictionary;
    DictKeys "قاموس" "کيلۍ" "kilai" [Dictionary] MapKeys;
    SetNew "ټولګه" "نوے" "naway" [] SetOf;
    SetAdd "ټولګه" "ورزيات_کړه" "warzyaat_ka" [SetOf,Item] SetOf;
    SetRemove "ټولګه" "لرې_کړه" "lare_ka" [SetOf,Item] SetOf;
    SetItems "ټولګه" "ارزښتونه" "arzakhtona" [SetOf] Items;
    Member "ټولګه" "شته" "shta" [SetOf,Item] Bool;
    Union "ټولګه" "ګډ" "gad" [SetOf,SetOf] SetOf;
    Intersect "ټولګه" "شريک" "shareek" [SetOf,SetOf] SetOf;
    Difference "ټولګه" "فرق" "farq" [SetOf,SetOf] SetOf;
    Enqueue "کتار" "ورزيات_کړه" "warzyaat_ka" [Ints,Int,Int] Checked(&Ints);
    First "کتار" "اول" "awal" [Ints] Maybe(&Int);
    Last "کتار" "اخر" "akhar" [Ints] Maybe(&Int);
    Dequeue "کتار" "اول_لرې_کړه" "awal_lare_ka" [Ints] Maybe(&Ints);
    Pop "کتار" "اخر_لرې_کړه" "akhar_lare_ka" [Ints] Maybe(&Ints);
    Priority "کتار" "لومړيتوب" "lumritob" [Ints] Maybe(&Ints);
    ArraySlice "لړۍ" "برخه_واخله" "barkha_wakhla" [Ints,Int,Int] Checked(&Ints);
    Reserve "لړۍ" "ځاے" "zay" [Ints,Int] Checked(&Ints);
    Insert "لړۍ" "کېږده" "kegda" [Ints,Int,Int] Checked(&Ints);
    Remove "لړۍ" "لرې_کړه" "lare_ka" [Ints,Int] Checked(&Ints);
    BinarySearch "لړۍ" "نيم_لټون" "nim_latun" [Ints,Int] Checked(&Maybe(&Int));
    Enumerate "لړۍ" "شمېرې" "shmere" [Ints] Ints;
    Zip "لړۍ" "جوړې" "jore" [Ints,Ints] Ints;
    Flatten "لړۍ" "نښلوه" "nakhlawa" [Ints,Ints] Ints;
    Group "لړۍ" "ډلې" "dale" [Ints] Ints;
    Take "لړۍ" "واخله" "wakhla" [Ints,Int] Checked(&Ints);
    Map "لړۍ" "واړوه" "warawa" [Ints,Unary] Ints;
    TakeMap "لړۍ" "لږ_واړوه" "lag_warawa" [Ints,Int,Unary] Checked(&Ints);
    Filter "لړۍ" "چاڼ" "chaan" [Ints,Predicate] Ints;
    Partition "لړۍ" "ووېشه" "wawesha" [Ints,Predicate] Ints;
    Fold "لړۍ" "راټول_کړه" "ratol_ka" [Ints,Int,Binary] Int;
    SortBy "لړۍ" "په_ترتيب" "pa_tarteeb" [Ints,CompareFn] Ints;
    ByteLength "UTF8" "اوږدوالے" "ogdwalay" [Text] Int;
    ByteSlice "UTF8" "برخه_واخله" "barkha_wakhla" [Text,Int,Int] Checked(&Text);
    ScalarSlice "ليک" "د_حرفونو_برخه" "da_harfoono_barkha" [Text,Int,Int] Checked(&Text);
    FileReplace "فايل" "بدل_کړه" "badal_ka" [Text,Text] Checked(&Int);
    FileChunk "فايل" "برخه_واخله" "barkha_wakhla" [Text,Int,Int] Checked(&Text);
    DateShift "وخت" "ورزيات_کړه" "warzyaat_ka" [Text,Int] Checked(&Text);
    LatinDigits "ليک" "شمېرې" "shmere" [Text] Text;
    PathChild "لار" "ورزيات_کړه" "warzyaat_ka" [Text,Text] Checked(&Text);
    Routes "HTTP" "پتې" "pate" [Text,Texts,Texts,Int] Checked(&Int);
}
pub fn spelling(t: Shape) -> String {
    match t {
        Maybe(ty) => format!("امکان[{}]", spelling(*ty)),
        Checked(ty) => format!("نتيجه[{}]", spelling(*ty)),
        Int => "پوره شمېره".into(),
        Decimal => "اعشاري شمېره".into(),
        Text => "ليک".into(),
        Bool => "هو_نه".into(),
        Ints => "لړۍ[پوره شمېره]".into(),
        Dictionary => "قاموس[K، V]".into(),
        MapKey => "K".into(),
        MapKeys => "لړۍ[K]".into(),
        MapValue => "V".into(),
        SetOf => "ټولګه[T]".into(),
        Item => "T".into(),
        Items => "لړۍ[T]".into(),
        Unary => "کار (پوره شمېره) -> پوره شمېره".into(),
        Predicate => "کار (پوره شمېره) -> هو_نه".into(),
        Binary => "کار (پوره شمېره، پوره شمېره) -> پوره شمېره".into(),
        CompareFn => "کار (پوره شمېره، پوره شمېره) -> هو_نه".into(),
        Texts => "لړۍ[ليک]".into(),
        Decimals => "لړۍ[اعشاري شمېره]".into(),
    }
}
impl Entry {
    pub fn signature(&self) -> String {
        format!(
            "{}.{}({}) -> {}  {}",
            self.module,
            self.name,
            self.args
                .iter()
                .copied()
                .map(spelling)
                .collect::<Vec<_>>()
                .join("، "),
            spelling(self.result),
            self.roman
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unambiguous() {
        let mut names = std::collections::HashSet::new();
        for e in ENTRIES {
            assert!(names.insert((e.module, e.name)));
            assert!(e.args.len() <= 4);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreign {
    pub python: Option<String>,
    pub timeout_ms: u32,
    pub alias: String,
    pub path: String,
    pub symbol: String,
    pub params: Vec<Shape>,
    pub result: Shape,
}
impl Shape {
    pub fn native_type(s: &str) -> Option<Self> {
        match s {
            "int" => Some(Int),
            "decimal" => Some(Decimal),
            "text" => Some(Text),
            "bool" => Some(Bool),
            "ints" => Some(Ints),
            _ => None,
        }
    }
    pub fn native_tag(self) -> Option<i64> {
        match self {
            Int => Some(1),
            Bool => Some(2),
            Text => Some(4),
            Ints => Some(5),
            Decimal => Some(8),
            _ => None,
        }
    }
}
