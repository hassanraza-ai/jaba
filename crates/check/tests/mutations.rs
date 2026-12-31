//! Bounded source edits on original UTF-8 byte boundaries. Keep each seed
//! reproducible across platforms without a dependency on an RNG crate.
use jaba_source::{Error, scan, scan_incomplete, token_end};

struct Sequence(u32);
impl Sequence {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 as usize) % n
    }
}

fn inspect(source: &str) -> Vec<String> {
    let mut diagnostics = Vec::new();
    let mut report = |errors: Vec<Error>| {
        for error in errors {
            let end = token_end(source, error.p);
            assert!(source.get(error.p..end).is_some(), "{source:?} {error:?}");
            for at in [error.related, error.later_use].into_iter().flatten() {
                assert!(source.is_char_boundary(at), "{source:?} {error:?}");
            }
            assert!(error.code < 9000, "{source:?} {error:?}");
            diagnostics.push(error.render("ملف.jaba", source, "machine"));
            diagnostics.push(error.render("ملف.jaba", source, "beginner"));
        }
    };
    match scan_incomplete(source) {
        Err(errors) => report(errors),
        Ok(tokens) => assert!(
            tokens.iter().all(|t| source.is_char_boundary(t.p)),
            "{source:?} {tokens:?}"
        ),
    }
    match scan(source) {
        Err(errors) => report(errors),
        Ok((tokens, warnings)) => {
            report(warnings);
            assert!(
                tokens.iter().all(|t| source.is_char_boundary(t.p)),
                "{source:?} {tokens:?}"
            );
            match jaba_syntax::parse(tokens) {
                Err(errors) => report(errors),
                Ok(ast) => match jaba_check::check_all(&ast) {
                    Ok(ir) => ir.verify().unwrap(),
                    Err(errors) => report(errors),
                },
            }
        }
    }
    diagnostics
}

#[test]
fn repeatable_diagnostics_after_utf8_edits() {
    let templates = [
        "وليکه(۲ جمع ۳ * ۴)\n",
        "نوم = \"مريم\"\r\nوليکه(نوم)\r\n",
        "x = [۱،۲،۳]\nوليکه(x[۰])",
        "کار_وکړه f(n: پوره شمېره) -> پوره شمېره\n    n + 1\nوليکه(f(۲))",
        "که سم نو\n    وليکه(\"سلام\")\nګنې\n    وليکه(۲)\n",
        "x = \"پښتو\"\ny = x\nوليکه(y)",
        "x = (۱، \"ژبه\")\nوليکه(x[۰])",
        "n = ۲ + ۳\nوليکه(\"نمره {n} 👩‍💻\")",
        include_str!("../../../examples/closures.jaba"),
        include_str!("../../../examples/patterns.jaba"),
    ];
    let edits = [
        "", " ", "\t", "\r", "\n", "\u{feff}", "\u{202e}", "\u{301}", "۰", "ز", "،", "()", "[",
        "]", "}", "{", "#", "ليک", "\"", "\\", "\0", "🐈", "..", "->", "-",
    ];
    let mut rng = Sequence(80401);
    let mut bad = 0;
    for template in templates {
        assert!(inspect(template).is_empty(), "{template}");
        for _ in 0..300 {
            let mut source = template.to_string();
            for _ in 0..=rng.below(3) {
                let mut points: Vec<_> = source.char_indices().map(|(i, _)| i).collect();
                points.push(source.len());
                let i = rng.below(points.len());
                let j = i + rng.below((points.len() - i).min(5));
                source.replace_range(points[i]..points[j], edits[rng.below(edits.len())]);
            }
            let first = inspect(&source);
            assert_eq!(first, inspect(&source), "{source:?}");
            bad += usize::from(!first.is_empty());
        }
    }
    assert!(bad > 1500 && bad < 3000, "{bad}");
    eprintln!("{bad} edited inputs with diagnostics out of 3000");
}
