fn check(s: &str) -> Result<(), u16> {
    let ast = jaba_syntax::parse(jaba_source::scan(s).unwrap().0).unwrap();
    jaba_check::check(&ast).map(|_| ()).map_err(|e| e.code)
}
#[test]
fn changes_require_exclusive_access() {
    for (s, code) in [
        ("x = [1]\nترتيب_کړه(x)", 2009),
        (
            "بدلېدونکی x = [1]\nr = قرض(x)\nسرچپه_کړه(x)\nوليکه(r[0])",
            3006,
        ),
        ("بدلېدونکی x = [1]\nد هر v په x کښې\n    ترتيب_کړه(x)", 3003),
        ("بدلېدونکی x = [1]\nورزيات_کړه(x,\"hi\")", 2003),
        ("بدلېدونکی x = [1]\ny = x\nسرچپه_کړه(x)", 3001),
        ("بدلېدونکی x = [\"a\"]\nورزيات_کړه(x,x[0])", 3002),
        ("x = [1]\nلوے(x)", 2034),
    ] {
        assert_eq!(check(s), Err(code), "{s}")
    }
    assert_eq!(
        check("بدلېدونکی x = [1]\nبدلېدونکی r = حواله(x)\nورزيات_کړه(r، 2)\nوليکه(x[1])"),
        Ok(())
    )
}
