#[test]
fn checked_decimals() {
    for (source, expected) in [
        ("ټاکلے x = 1.0 / 3.0", 2010),
        ("ټاکلے x = 1.0 / 0.0", 2010),
        ("ټاکلے x = 0.000001 * 0.1", 2010),
        ("x = 1 + 2.0", 2003),
        ("x = 1.1 ** 2.0", 2003),
        ("x = [0.25, 1]", 2003),
        ("x: اعشاري شمېره = 2", 2003),
        ("x = [2][0.0]", 2003),
        ("x = 9223372036854.775808", 2002),
        ("x = 0.0000001", 2035),
    ] {
        let (t, _) = jaba_source::scan(source).unwrap();
        let code = match jaba_syntax::parse(t) {
            Ok(ast) => jaba_check::check(&ast).unwrap_err().code,
            Err(e) => e[0].code,
        };
        assert_eq!(code, expected, "{source}");
    }
}
