use jaba_syntax::*;
fn read(s: &str) -> Result<Program, Vec<jaba_source::Error>> {
    parse(jaba_source::scan(s).unwrap().0)
}
#[test]
fn fixtures() {
    for s in [
        include_str!("../../../examples/score.jaba"),
        include_str!("../../../examples/salam.jaba"),
        "که x د 18 نه کم دے يا x 60 يا زيات دے نو\n    وليکه(1)\nګنې که سم نو\n    وليکه('A')",
        "تر څو نه x == 7\n    دوام ورکړه\nد هر x په a کښې\n    ودرېږه\nد 1 نه تر 4 پورې\n    وليکه(x)",
        "ښکاره کار_وکړه f(a: پوره شمېره، b = 2) -> پوره شمېره\n    واپس ورکړه a طاقت b\nf(a = 2)",
        "ټاکلے x = 1\nبدلېدونکی xs: لړۍ[پوره شمېره] برابر کړه [x, 3]\nوليکه(xs[0])",
        "x = 1 جمع 2 ضرب 3 منفي 4 تقسيم 2 باقي 2",
    ] {
        read(s).unwrap();
    }
}
#[test]
fn reject() {
    for s in [
        "که x",
        "a =",
        "کار_وکړه f(,)\n    a",
        "x 5 يا زيات",
        "1 < x < 8",
        "وليکه(\"{a\")",
        "x =",
        "a: b = 1",
        "x = [1,]",
        "که سم نو\nوليکه(x)",
    ] {
        assert!(read(s).is_err(), "{s}")
    }
}
#[test]
fn aliases() {
    for (phrase, op) in [
        ("د 2 نه کم دے", "<"),
        ("د 2 نه زيات دے", ">"),
        ("2 يا کم دے", "<="),
        ("2 يا زيات دے", ">="),
        ("د 2 سره برابر دے", "=="),
        ("د 2 سره برابر نه دے", "!="),
    ] {
        for s in [format!("x {phrase}"), format!("x {op} 2")] {
            let ast = read(&s).unwrap();
            assert!(matches!(&ast.top[0].1,St::Expr(E(_,X::Binary(x,_,_))) if *x==op));
        }
    }
}
