use jaba_source::scan;
use jaba_syntax::parse;

#[test]
fn bounds_and_docs() {
    let p = parse(scan("## abc\nکار_وکړه f()\n    1").unwrap().0).unwrap();
    assert_eq!(p.funcs[0].doc, "abc\n");
    for s in [
        "کار_وکړه f(x: تش)\n    1".to_string(),
        "x: لړۍ[تش] = []".to_string(),
        format!("({}0){}", "1+".repeat(180), "+1".repeat(150)),
        format!("{}0", "-".repeat(300)),
        format!("{}0", "1**".repeat(300)),
    ] {
        assert!(parse(scan(&s).unwrap().0).is_err());
    }
}

#[test]
fn bounded_random_syntax() {
    let atoms = [
        "x",
        "1",
        "که",
        "نو",
        "وليکه",
        "\n",
        "    ",
        "[",
        "]",
        "(",
        ")",
        "==",
        "**",
        "-",
        "نه",
        "د",
        "تر",
        "ګنې",
        "\u{202e}",
        "\r\n",
        "\t",
        "##",
        "é",
        "\"x\"",
        "،",
        "\0",
        "۱",
        "١",
        "{",
        "'",
        "=",
        " ",
    ];
    let mut seed = 0x10203040u32;
    for _ in 0..5000 {
        let mut s = String::new();
        for _ in 0..(seed % 60 + 1) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(atoms[(seed >> 16) as usize % atoms.len()]);
        }
        if let Ok((t, _)) = scan(&s) {
            let _ = parse(t);
        }
    }
}
