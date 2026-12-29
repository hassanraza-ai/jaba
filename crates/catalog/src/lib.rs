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
