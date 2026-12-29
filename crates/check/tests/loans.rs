fn check(source: &str) -> Result<(), u16> {
    let ast = jaba_syntax::parse(jaba_source::scan(source).unwrap().0).unwrap();
    jaba_check::check(&ast).map(|_| ()).map_err(|e| e.code)
}
#[test]
fn reject_conflicts() {
    let owner = "بدلېدونکی x = \"a\"\n";
    for (src, code) in [
        ("x = انتقال(x)", 3002),
        ("r = قرض(x)\nx = \"b\"\nوليکه(r)", 3006),
        ("r = قرض(x)\ny = انتقال(x)\nوليکه(r)", 3001),
        ("بدلېدونکی r = حواله(x)\nوليکه(x)\nr = \"c\"", 3006),
        (
            "بدلېدونکی r = حواله(x)\nبدلېدونکی s = حواله(x)\ns = \"b\"\nوليکه(r)",
            3006,
        ),
        ("بدلېدونکی r = حواله(x)\ns = قرض(x)\nوليکه(r)", 3006),
        (
            "r = قرض(x)\nد 1 نه تر 2 پورې\n    وليکه(r)\n    x = \"b\"",
            3006,
        ),
        ("r = قرض(x)\nکه سم نو\n    x = \"b\"\nوليکه(r)", 3006),
        ("r = قرض(x)\ny = r", 3002),
        ("r = قرض(x)\nr = \"different\"", 2009),
        ("y = \"b\"\nبدلېدونکی r = حواله(y)", 3005),
        ("بدلېدونکی r = قرض(x)", 3005),
        ("y = انتقال(x)\nr = حواله(x)", 3001),
        ("r = قرض(\"temporary\")", 3004),
        (
            "کار_وکړه run(مالک a: ليک)\n    وليکه(a)\nrun(x)\nوليکه(x)",
            3001,
        ),
        ("کار_وکړه f()\n    y = \"b\"\n    r = قرض(y)\n    r", 3002),
    ] {
        assert_eq!(check(&format!("{owner}{src}")), Err(code), "{src}")
    }
}
#[test]
fn shared_reads_and_final_use() {
    for source in [
        include_str!("../../../examples/loans.jaba"),
        "بدلېدونکی x = 2\nr = قرض(x)\ns = قرض(x)\nوليکه(r)\nوليکه(s)\nx = 4",
        "بدلېدونکی x = 2\nr = قرض(x)\nکه سم نو\n    وليکه(r)\nګنې\n    x = 3",
        "بدلېدونکی x = 2\nد 1 نه تر 5 پورې\n    r = قرض(x)\n    وليکه(r)\n    x = 3",
        "بدلېدونکی x = 1\nبدلېدونکی r = حواله(x)\nr = r + 1\nوليکه(x)",
        "کار_وکړه f(x: ليک) -> ليک\n    نقل(x)",
    ] {
        assert_eq!(check(source), Ok(()), "{source}")
    }
}
