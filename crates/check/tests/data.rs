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

#[test]
fn aggregate_array_identity_and_location() {
    let src = "جوړ_کړه A\n    x: ليک\nجوړ_کړه B\n    x: ليک\nxs = [A(\"حسن\"), B(\"عمر\")]";
    let e = error(src);
    assert_eq!(e.code, 2003);
    assert_eq!(e.p, src.find("B(").unwrap());
    assert_eq!(e.related, src.find("A("));
    assert!(e.msg.contains("A") && e.msg.contains("B") && e.hint.contains("لړۍ"));
}

#[test]
fn aggregate_array_constraints() {
    let prefix = "جوړ_کړه A\n    ښکاره x: ليک\nانتخاب E\n    None\n    Name(ليک)\n";
    for (src, code) in [
        ("a = A(\"x\")\nxs = [a]\nوليکه(a.x)", 3001),
        ("xs = [A(\"x\")]\na = xs[0]", 3002),
        ("xs = [E.None]\nد هر a په xs کښې\n    b = a", 3002),
        ("بدلېدونکی xs: لړۍ[A] = []\nورزيات_کړه(xs, E.None)", 2003),
        ("بدلېدونکی xs = [A(\"x\")]\nترتيب_کړه(xs)", 2003),
        ("xs = [E.None]\nوليکه(شمېر(xs, E.None))", 2003),
        ("xs = [E.None]\nوليکه(مجموعه(xs))", 2003),
        ("xs = [E.None]\nوليکه(xs[0])", 2003),
        ("xs = [E.None]\nوليکه(xs[0] == E.None)", 2003),
        ("جوړ_کړه Loop\n    xs: لړۍ[Loop]", 4011),
        ("جوړ_کړه C\n    xs: لړۍ[D]\nجوړ_کړه D\n    c: C", 4011),
    ] {
        assert_eq!(error(&format!("{prefix}{src}")).code, code, "{src}");
    }
}

#[test]
fn last_nominal_slot_keeps_array_identity() {
    let mut src = String::new();
    for i in 0..112 {
        src.push_str(&format!("جوړ_کړه T{i}\n    ښکاره x: پوره شمېره\n"));
    }
    src.push_str("xs: لړۍ[T111] = [T111(7)]\nوليکه(xs[0].x)");
    let ast = jaba_syntax::parse(jaba_source::scan(&src).unwrap().0).unwrap();
    jaba_check::check(&ast).unwrap().verify().unwrap();
    assert_eq!(error(&src.replace("[T111(7)]", "[T0(7)]")).code, 2003);
}

#[test]
fn nested_array_constraints() {
    for (src, code) in [
        ("xs = [[1], [\"two\"]]", 2003),
        ("xs = [[1], 2]", 2003),
        ("xs = [[], []]", 2006),
        ("xs = [[1]]\nrow = xs[0]", 3002),
        ("xs = [[1]]\nوليکه(مجموعه(xs))", 2003),
        ("xs = [[[[[1]]]]]", 4001),
        ("xs: لړۍ[لړۍ[لړۍ[لړۍ[لړۍ[ليک]]]]] = []", 4001),
        ("جوړ_کړه Node\n    children: لړۍ[لړۍ[Node]]", 4011),
    ] {
        assert_eq!(error(src).code, code, "{src}");
    }
}

#[test]
fn tuple_identity_and_ownership() {
    for (src, code) in [
        ("(a,b) = 1", 2047),
        ("(a,b,c) = (1,2)", 2048),
        ("(a,(b,c)) = (1,(2,3,4))", 2048),
        ("v: (ليک، ليک) = (\"x\", \"y\", \"z\")", 2048),
        ("(a,a) = (1,2)", 1003),
        ("v = (1,2)\n(a,b) = v\nوليکه(v[0])", 3001),
        ("v = (1,\"x\")\ns = v[1]", 3002),
        ("کار_وکړه f(v: (ليک، ليک))\n    (a,b) = v", 3002),
        ("v = (1,2)\ni = 1\nوليکه(v[i])", 2049),
        ("v = (1,2)\nوليکه(v[2])", 2049),
        ("v = (1, [])", 2006),
        ("جوړ_کړه Node\n    f: (ليک، Node)", 4011),
    ] {
        assert_eq!(error(src).code, code, "{src}");
    }
    let e = error("a: (ليک، پوره شمېره) = (\"x\",1)\nb = (1,\"y\")\nxs = [a,b]");
    assert_eq!(e.code, 2003);
    assert!(e.msg.contains("(ليک، پوره شمېره)") && e.msg.contains("(پوره شمېره، ليک)"));
    let tokens = jaba_source::scan("(1,b) = (1,2)").unwrap().0;
    assert_eq!(jaba_syntax::parse(tokens).err().unwrap()[0].code, 113);
}

#[test]
fn expected_tuple_members_reach_empty_literals() {
    let src = r#"جوړ_کړه Box
    row: (ليک، لړۍ[پوره شمېره])
انتخاب Group
    Row((ليک، لړۍ[پوره شمېره]))
بدلېدونکی rows: لړۍ[(ليک، لړۍ[پوره شمېره])] = [("a", [])]
ورزيات_کړه(rows، ("b", []))
x = Box(("c", []))
y = Group.Row(("d", []))
"#;
    let ast = jaba_syntax::parse(jaba_source::scan(src).unwrap().0).unwrap();
    jaba_check::check(&ast).unwrap().verify().unwrap();
}

#[test]
fn patterns_check_each_nested_choice_and_guard() {
    let prefix =
        "انتخاب E\n    Name(ليک)\n    Empty\nانتخاب Wrap\n    One(E)\nوګوره Wrap.One(E.Empty)\n";
    for (arms, code) in [
        ("One(Empty())\n        وليکه(1)", 2030),
        ("One(v) که سم نو\n        وليکه(1)", 2030),
        ("One(v) که ناسم نو\n        وليکه(1)", 2028),
        ("One(v) که 1 نو\n        وليکه(1)", 2003),
        ("One(Name())\n        وليکه(1)", 2029),
        ("One(Other.Empty)\n        وليکه(1)", 2027),
        ("One(Name(Empty()))\n        وليکه(1)", 2020),
        ("One((a,b))\n        وليکه(1)", 2047),
        (
            "One(E.Empty)\n        وليکه(1)\n    One(Empty()) که سم نو\n        وليکه(2)",
            2028,
        ),
        (
            "One(E.Empty)\n        وليکه(1)\n    One(Name(n))\n        وليکه(n)\n    One(v)\n        وليکه(2)",
            2028,
        ),
        (
            "One(Name(n))\n        x = n\n    One(E.Empty)\n        وليکه(1)",
            3002,
        ),
    ] {
        assert_eq!(error(&format!("{prefix}    {arms}")).code, code, "{arms}");
    }
    let tuple = "x: امکان[(ليک، ليک)] = شته((\"a\",\"b\"))\nوګوره x\n    شته";
    for (items, code) in [("((a,b,c))", 2048), ("((a,a))", 1003)] {
        assert_eq!(
            error(&format!("{tuple}{items}\n        وليکه(0)")).code,
            code
        );
    }
}

#[test]
fn outcomes_belong_to_the_selected_arm() {
    let src = "انتخاب E
    A
    B
انتخاب Wrap
    Both(امکان[ليک], E)
وګوره Wrap.Both(نشته, E.B)
    Both(x, A()) که سم نو
        وګوره x
            شته(n)
                وليکه(n)
            نشته
                وليکه(0)
    Both(شته(n), e)
        وليکه(n)
    Both(نشته(), e)
        وليکه(1)";
    let ast = jaba_syntax::parse(jaba_source::scan(src).unwrap().0).unwrap();
    jaba_check::check(&ast).unwrap();
    let ignored = src.replace("وګوره x\n            شته(n)\n                وليکه(n)\n            نشته\n                وليکه(0)","وليکه(0)");
    assert_eq!(error(&ignored).code, 2034);
}
