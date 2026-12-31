fn check(s: &str) -> Result<usize, u16> {
    let ast = jaba_syntax::parse(jaba_source::scan(s).unwrap().0).map_err(|es| es[0].code)?;
    jaba_check::check(&ast)
        .map(|v| v.bodies.len())
        .map_err(|e| e.code)
}
const CONTRACT: &str = "خاصيت Show\n    کار_وکړه get(خپل) -> ليک\nجوړ_کړه Data\n    value: ليک\n";
const IMPL: &str = "عملي_کړه Show د Data\n    کار_وکړه get(خپل) -> ليک\n        نقل(خپل.value)\n";
const COPY: &str = "کار_وکړه copy[T](x: T) -> T\n    نقل(x)\n";
#[test]
fn distinct_specializations() {
    assert_eq!(check(include_str!("../../../examples/traits.jaba")), Ok(5));
    let s = format!(
        "{COPY}وليکه(copy[ليک](\"ه\"))\nوليکه(copy[ليک](\"ب\"))\nوليکه(copy[پوره شمېره](1))"
    );
    assert_eq!(check(&s), Ok(3));
    let s = format!(
        "{COPY}کار_وکړه pair[T, U](x: T,y: U) -> T\n    copy[T](x)\nوليکه(pair[ليک, هو_نه](\"hi\",سم))"
    );
    assert_eq!(check(&s), Ok(3));
}
#[test]
fn invalid_contracts() {
    for (src, code) in [
        (format!("{CONTRACT}{IMPL}{IMPL}"), 2042),
        (format!("{CONTRACT}{}", IMPL.replace("Show", "Other")), 2041),
        (format!("{CONTRACT}{}", IMPL.replace("get", "other")), 2043),
        (
            format!("{CONTRACT}{}", IMPL.replace("-> ليک", "-> تش")),
            2043,
        ),
        (
            format!(
                "{}{IMPL}",
                CONTRACT.replace("جوړ_کړه", "    کار_وکړه other(خپل) -> تش\nجوړ_کړه")
            ),
            2044,
        ),
        (
            format!("{CONTRACT}کار_وکړه f[T: Show](x:T)\n    وليکه(x.get())\nf[Data](Data(\"a\"))"),
            2046,
        ),
        (format!("{COPY}copy[ليک,ليک](\"a\")"), 2045),
        (format!("{COPY}copy(\"a\")"), 2045),
        (format!("{COPY}copy[Unknown](1)"), 2001),
        (format!("{COPY}copy[ليک](1)"), 2003),
        (COPY.replace("[T]", "[T,T]"), 2040),
        (COPY.replace("[T]", "[T: NoTrait]"), 2041),
        (
            format!("{}copy[ليک](\"a\")", COPY.replace("نقل(x)", "x")),
            3002,
        ),
        ("خاصيت Show\n    کار_وکړه f(x) -> تش".to_owned(), 111),
        ("خاصيت Show\n    کار_وکړه f(خپل)".to_owned(), 112),
    ] {
        assert_eq!(check(&src), Err(code), "{src}")
    }
}
#[test]
fn recursive_instances() {
    assert_eq!(
        check("کار_وکړه f[T](x:T) -> تش\n    f[T](x)\nf[ليک](\"a\")"),
        Ok(2)
    );
    assert_eq!(
        check("کار_وکړه f[T](x:T) -> تش\n    f[نتيجه[T,T]](x)\nf[ليک](\"a\")"),
        Err(4012)
    );
}

const BOX: &str = "جوړ_کړه Box[T]\n    ښکاره item: T\n";

#[test]
fn generic_records_keep_exact_types_and_ownership() {
    for (body, expected) in [
        ("x = Box[ليک](\"حسن\")\nوليکه(x.item)", Ok(1)),
        (
            "x = Box[Box[ليک]](Box[ليک](\"x\"))\nوليکه(x.item.item)",
            Ok(1),
        ),
        ("x: Box[ليک] = Box[پوره شمېره](0)", Err(2003)),
        ("x = [Box[ليک](\"a\"),Box[پوره شمېره](9)]", Err(2003)),
        ("x = Box[ليک](1)", Err(2003)),
        ("x = Box[ليک](\"x\")\ny = x.item", Err(3002)),
        ("x = Box[ليک](\"x\")\ny = [x]\nوليکه(x.item)", Err(3001)),
        ("x = Box(1)", Err(2045)),
        ("x = Box[ليک,ليک](\"a\")", Err(2045)),
        ("x = Box[Unknown](\"x\")", Err(2001)),
        ("جوړ_کړه Box[U]\n    other: U", Err(1004)),
        ("جوړ_کړه Other[T,T]\n    field: T", Err(2040)),
        ("جوړ_کړه Other[T:Unknown]\n    field: T", Err(2041)),
        (
            "جوړ_کړه Loop[T]\n    one: Loop[لړۍ[T]]\nx: Loop[ليک] = 0",
            Err(4011),
        ),
        (
            "جوړ_کړه A[T]\n    b: B[T]\nجوړ_کړه B[T]\n    a: A[T]\nx: A[ليک] = 0",
            Err(4011),
        ),
        ("جوړ_کړه A\n    b: Box[A]", Err(4011)),
    ] {
        assert_eq!(check(&format!("{BOX}{body}")), expected, "{body}");
    }
}

#[test]
fn container_parameters_and_bounds() {
    assert_eq!(
        check(include_str!("../../../examples/containers.jaba")),
        Ok(3)
    );
    let src = format!("{CONTRACT}{IMPL}جوړ_کړه Box[T:Show]\n    ښکاره item: T\n");
    assert_eq!(check(&format!("{src}x = Box[Data](Data(\"a\"))")), Ok(2));
    assert_eq!(check(&format!("{src}x = Box[ليک](\"a\")")), Err(2046));
    let deep = format!("{BOX}x: {}ليک{} = 0", "Box[".repeat(33), "]".repeat(33));
    assert_eq!(check(&deep), Err(4012));
    let src = format!("{BOX}{COPY}x = Box[ليک](\"x\")\ny = copy[Box[ليک]](x)\nوليکه(y.item)");
    assert_eq!(check(&src), Ok(2));
}

#[test]
fn collection_layouts_and_aliases() {
    let deep = format!("x: {}ليک{} = 0", "قاموس[ليک، ".repeat(33), "]".repeat(33));
    assert_eq!(check(&deep), Err(4012));
    for (ty, expected) in [
        ("قاموس[ليک، پوره شمېره]", Ok(1)),
        ("قاموس[پوره شمېره، (ليک، لړۍ[ليک])]", Ok(1)),
        ("قاموس[ليک، ټولګه[حرف]]", Ok(1)),
        ("ټولګه[اعشاري شمېره]", Ok(1)),
        ("ټولګه[لړۍ[ليک]]", Err(2050)),
        ("قاموس[ليک]", Err(2045)),
        ("قاموس[ليک، تالا]", Err(2051)),
        ("قاموس[ليک، Unknown]", Err(2001)),
    ] {
        assert_eq!(
            check(&format!("xs: لړۍ[{ty}] = []\nوليکه(اوږدوالے(xs))")),
            expected,
            "{ty}"
        );
    }
    assert_eq!(
        check("xs: لړۍ[قاموس] = []\nys: لړۍ[قاموس[ليک، پوره شمېره]] = xs"),
        Ok(1)
    );
}

#[test]
fn declared_shapes_select_complete_specializations() {
    assert!(check(include_str!("../../../examples/context.jaba")).is_ok());
    for (body, want) in [
        ("a: ليک = copy(\"a\")\nb = copy[ليک](\"b\")", Ok(2)),
        ("a: لړۍ[ليک] = copy([])", Ok(2)),
        ("a: ليک = copy(1)", Err(2003)),
        ("a: ليک = copy[پوره شمېره](1)", Err(2003)),
        (
            "کار_وکړه f(a: ليک = copy(\"x\")) -> ليک\n    copy(a)\nوليکه(f())",
            Ok(3),
        ),
        (
            "کار_وکړه f() -> ليک\n    که سم نو\n        واپس ورکړه copy(\"x\")\n    copy(\"y\")",
            Ok(3),
        ),
        (
            "کار_وکړه f[T,U](a:T,b:U) -> T\n    نقل(a)\nx: ليک = f(\"a\",1)",
            Err(2045),
        ),
        (
            "کار_وکړه f[T](a:T) -> (T,T)\n    (نقل(a),نقل(a))\nx: (ليک,پوره شمېره) = f(\"a\")",
            Err(2045),
        ),
        (
            "کار_وکړه f[T](a:T) -> لړۍ[T]\n    [نقل(a)]\nx: لړۍ[ليک] = f(\"a\")",
            Ok(2),
        ),
        (
            "کار_وکړه f[T](a:T) -> امکان[T]\n    شته(نقل(a))\nx: امکان[ليک] = f(\"a\")\nوګوره x\n    شته(n)\n        وليکه(n)\n    نشته\n        وليکه(0)",
            Ok(2),
        ),
    ] {
        assert_eq!(check(&format!("{COPY}{body}")), want, "{body}");
    }
    assert_eq!(
        check(&format!(
            "{CONTRACT}کار_وکړه f[T: Show](x:T) -> T\n    نقل(x)\ny: Data = f(Data(\"x\"))"
        )),
        Err(2046)
    );
}

#[test]
fn method_arguments_preserve_nested_expected_types_and_ownership() {
    let method = "جوړ_کړه Test\n    item: ليک\n    کار_وکړه f(خپل، x: (ليک، امکان[ليک])) -> ليک\n        نقل(x[0])\nt = Test(\"x\")\n";
    for (case, want) in [
        ("وليکه(t.f(x = (\"y\", نقل(نشته))))", Ok(2)),
        ("وليکه(t.f((\"y\", انتقال(نشته))))", Ok(2)),
        ("وليکه(t.f((\"y\", نقل(شته(0)))))", Err(2003)),
        (
            "a = \"y\"\nوليکه(t.f((انتقال(a), نشته)))\nوليکه(a)",
            Err(3001),
        ),
    ] {
        assert_eq!(check(&format!("{method}{case}")), want, "{case}");
    }
}
