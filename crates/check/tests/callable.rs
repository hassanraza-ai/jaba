fn check(src: &str) -> Result<(), u16> {
    let ast = jaba_syntax::parse(jaba_source::scan(src).unwrap().0).map_err(|es| es[0].code)?;
    jaba_check::check(&ast)
        .and_then(|p| p.verify())
        .map_err(|e| e.code)
}

#[test]
fn typed_function_values() {
    let prefix = "کار_وکړه double(x: پوره شمېره)\n    x * 2\n";
    for (body, want) in [
        ("f = double\nوليکه(f(9))", Ok(())),
        ("f = double\nh = نقل(f)\nوليکه(f(h(5)))", Ok(())),
        ("f = double\ng = f\nوليکه(f(5))", Err(3001)),
        ("f = double\nوليکه(f(\"x\"))", Err(2003)),
        ("f = double\nوليکه(f(x=3))", Err(2008)),
        ("f = double\nوليکه(f())", Err(2008)),
        ("f: کار(ليک) -> ليک = double", Err(2003)),
        ("f: کار(تش) -> تش = double", Err(2005)),
        ("f = 4\nوليکه(f(1))", Err(2007)),
        ("کار_وکړه g(x)\n    x\nf = g", Err(2053)),
        (
            "کار_وکړه g(x)\n    x\nf: کار(پوره شمېره) -> پوره شمېره = g\nوليکه(f(1))",
            Ok(()),
        ),
        (
            "کار_وکړه take(مالک x: ليک) -> ليک\n    x\nf = take",
            Err(2052),
        ),
        ("کار_وکړه take(x: ليک) -> ليک\n    x\nf = take", Err(3002)),
        (
            "کار_وکړه choose(f: کار(پوره شمېره) -> پوره شمېره) -> کار(پوره شمېره) -> پوره شمېره\n    f",
            Err(3002),
        ),
        (
            "کار_وکړه call(f: کار(پوره شمېره) -> پوره شمېره) -> پوره شمېره\n    f(0)\nx = بې_انتظاره(call(double))",
            Err(3102),
        ),
    ] {
        assert_eq!(check(&format!("{prefix}{body}")), want, "{body}");
    }
}

#[test]
fn indirect_guard_effects_are_checked_after_all_bodies() {
    let src = "کار_وکړه run(f: کار(پوره شمېره) -> تش، m: تالا) -> تش\n    تالا_کړه(m) په_نوم guard\n        f(1)\nکار_وکړه work(x: پوره شمېره) -> تش\n    تم_شه(x)\nm = تالا(0)\nrun(work,m)";
    assert_eq!(check(src), Err(3106));
    assert_eq!(check(&src.replace("تم_شه(x)", "وليکه(x)")), Ok(()));
}

const FIRST: &str = "کار_وکړه first(xs: لړۍ[ليک], i: پوره شمېره) -> ليک\n    نقل(xs[i])\n";
const LOCAL: &str = "بدلېدونکی xs = [\"حسن\"]\nf = کار(first, قرض(xs))\n";

#[test]
fn borrowed_captures_are_scoped_to_their_last_call() {
    for (body, want) in [
        ("وليکه(f(0))\nورزيات_کړه(xs,\"a\")", Ok(())),
        ("ورزيات_کړه(xs,\"a\")\nوليکه(f(0))", Err(3006)),
        ("xs = [\"a\"]\nوليکه(f(0))", Err(3006)),
        ("ys = xs\nوليکه(f(0))", Err(3006)),
        ("بدلېدونکی edit = حواله(xs)\nوليکه(f(0))", Err(3006)),
        ("g = f", Err(2055)),
        ("g = نقل(f)", Err(2055)),
        ("g = قرض(f)", Err(2055)),
        ("values = [f]", Err(2055)),
        ("که سم نو\n    xs = []\nوليکه(f(0))", Err(3006)),
    ] {
        assert_eq!(check(&format!("{FIRST}{LOCAL}{body}")), want, "{body}");
    }
}

#[test]
fn explicit_captures_and_escape() {
    let hold = "کار_وکړه hold(names: لړۍ[ليک]) -> کار(پوره شمېره) -> ليک\n    ";
    for (body, want) in [
        ("کار(first, قرض(names))", Err(2055)),
        ("f = کار(first, قرض(names))\n    f", Err(2055)),
        ("کار(first, انتقال(names))", Err(3002)),
        ("کار(first, نقل(names))", Ok(())),
        ("کار(first, names)", Err(2054)),
        ("کار(first, حواله(names))", Err(2054)),
        ("کار(first, نقل(1))", Err(2003)),
    ] {
        assert_eq!(check(&format!("{FIRST}{hold}{body}")), want, "{body}");
    }
    assert_eq!(
        check(&format!(
            "{FIRST}xs = [\"x\"]\nf = کار(first,انتقال(xs))\nوليکه(xs[0])"
        )),
        Err(3001)
    );
    assert_eq!(
        check(include_str!("../../../examples/closures.jaba")),
        Ok(())
    );
}
