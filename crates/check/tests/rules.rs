fn verify(s: &str) -> Result<(), u16> {
    let ts = jaba_source::scan(s).unwrap().0;
    let a = jaba_syntax::parse(ts).unwrap();
    jaba_check::check(&a).map(|_| ()).map_err(|e| e.code)
}
#[test]
fn pass() {
    for s in [
        include_str!("../../../examples/score.jaba"),
        "نوم = \"حسن\"\nوليکه(نوم)\nوليکه(نوم)",
        "کار_وکړه f(x، y = 5)\n    x جمع y\nوليکه(f(y=3,x=2))",
        "کار_وکړه شروع()\n    وليکه(1)",
        "ټاکلے x = 3 * 4\nوليکه(x)",
        "a = [1,2]\nد هر x په a کښې\n    وليکه(x)",
        "بدلېدونکی x = 0\nد 1 نه تر 10 پورې\n    x = x + 1\nوليکه(x)",
        "بدلېدونکی x = \"a\"\ny = x\nx = \"b\"\nوليکه(x)",
        "کار_وکړه f(x: پوره شمېره) -> پوره شمېره\n    که x == 0 نو\n        واپس ورکړه 1\n    x * f(x - 1)\nوليکه(f(4))",
    ] {
        assert_eq!(verify(s), Ok(()), "{s}")
    }
}
#[test]
fn reject() {
    for (s, n) in [
        ("x = 1\nx = 2", 2009),
        ("y = \"a\"\na = y\nوليکه(y)", 3001),
        ("y = \"a\"\nکه سم نو\n    a = y\nوليکه(y)", 3001),
        ("y = \"a\"\nد 1 نه تر 2 پورې\n    a = y", 3001),
        ("x = [\"a\"]\ny = x[0]", 3002),
        ("کار_وکړه f(x: ليک)\n    x\nوليکه(f(\"a\"))", 3002),
        ("کار_وکړه f(x)\n    f(x)", 2013),
        ("x = 1\nکار_وکړه شروع()\n    وليکه(1)", 2012),
        ("x = 1 + \"a\"", 2003),
        ("x = []", 2006),
        ("وليکه(y)", 1001),
        ("ټاکلے x = 3 / 0", 2010),
        ("وليکه(1,2)", 2008),
    ] {
        assert_eq!(verify(s), Err(n), "{s}")
    }
}

#[test]
fn signed_integer_ir() {
    let src = "x = 2147483648";
    let ast = jaba_syntax::parse(jaba_source::scan(src).unwrap().0).unwrap();
    let ir = jaba_check::check(&ast).unwrap();
    let (_, jaba_ir::Inst::Set(r, jaba_ir::Op::Literal(jaba_ir::Lit::Int(value)))) =
        &ir.bodies[0].code[0]
    else {
        panic!("expected integer literal")
    };
    assert_eq!(ir.types[*r], jaba_ir::INT);
    assert_eq!(*value, 2147483648i64);
}

#[test]
fn overlapping_borrows() {
    for source in [
        "بدلېدونکی a = [1]\nد هر x په a کښې\n    a = [2]",
        "بدلېدونکی x = \"a\"\nx = x",
        "کار_وکړه f(a: ليک,b: لړۍ[ليک])\n    وليکه(a)\nx = \"a\"\nf(x,[x])",
    ] {
        assert!(matches!(verify(source), Err(3002 | 3003)), "{source}");
    }
}

#[test]
fn earlier_constants_only() {
    assert_eq!(
        verify(
            "ټاکلے a = 2\nکار_وکړه f()\n    a\nټاکلے b = a + 1\nکار_وکړه g()\n    b\nوليکه(f()+g())"
        ),
        Ok(())
    );
    assert_eq!(
        verify("کار_وکړه f()\n    a\nټاکلے a = 2\nوليکه(f())"),
        Err(1001)
    );
}
