use jaba_source::Error;
fn error(source: &str) -> Error {
    let t = jaba_source::scan(source).unwrap().0;
    let ast = jaba_syntax::parse(t).unwrap();
    jaba_check::check(&ast).unwrap_err()
}
#[test]
fn exhaustive_and_unique() {
    let prefix =
        "انتخاب Light\n    Red\n    Green\nوګوره Light.Red\n    Light.Red\n        وليکه(1)\n";
    let e = error(prefix);
    assert_eq!(e.code, 2030);
    assert!(e.msg.contains("Green") && e.related.is_some());
    assert_eq!(
        error(&format!("{prefix}    Red\n        وليکه(2)")).code,
        2028
    );
    assert_eq!(
        error(&format!("{prefix}    Other.Green\n        وليکه(2)")).code,
        2027
    );
}
#[test]
fn typed_payload_and_ownership() {
    let prefix = "انتخاب E\n    Name(ليک)\n    Empty\n";
    for (src, code) in [
        ("a = E.Name(1)", 2003),
        ("a = E.Name", 2021),
        ("a = E.Unknown", 2022),
        ("x = \"a\"\na = E.Name(x)\nوليکه(x)", 3001),
        (
            "a = E.Empty\nb = a\nوګوره a\n    Name(x)\n        وليکه(x)\n    Empty\n        وليکه(0)",
            3001,
        ),
        (
            "وګوره E.Empty\n    Name\n        وليکه(1)\n    Empty\n        وليکه(0)",
            2029,
        ),
        (
            "کار_وکړه f(e: E) -> ليک\n    وګوره e\n        Name(x)\n            واپس ورکړه x\n        Empty\n            واپس ورکړه \"\"",
            3002,
        ),
    ] {
        assert_eq!(error(&format!("{prefix}{src}")).code, code, "{src}")
    }
}
#[test]
fn fields_and_constructors() {
    let prefix = "جوړ_کړه Box\n    x: ليک\n    ښکاره y: ليک\n";
    for (src, code) in [
        ("b = Box(\"a\",\"b\")\nوليکه(b.x)", 2025),
        ("b = Box(\"a\",\"b\")\nz = b.y", 3002),
        ("b = Box(x=\"a\",x=\"c\")", 2021),
        ("b = Box(\"a\",1)", 2003),
        ("b: Other = Box(\"a\",\"b\")", 2001),
        ("b = Box(\"a\",\"b\")\nb.f()", 1001),
        ("انتخاب Box\n    X", 1004),
        ("کار_وکړه Box()\n    0", 1004),
    ] {
        assert_eq!(error(&format!("{prefix}{src}")).code, code, "{src}")
    }
}
#[test]
fn recursive_fields_are_diagnosed() {
    assert_eq!(
        error("جوړ_کړه A\n    b: B\nانتخاب B\n    Yes(A)\n    No").code,
        4011
    )
}
